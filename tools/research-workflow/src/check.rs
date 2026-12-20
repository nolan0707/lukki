use std::fs;
use std::path::Path;

use crate::model::{Artifact, Diagnostic, Phase, State};
use crate::store::{sha256_file, topic_dir};

pub fn check_state(root: &Path, state: &State) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    check_artifacts(root, state, &mut diagnostics);
    check_review(state, &mut diagnostics);
    check_questions(root, state, &mut diagnostics);
    check_requirements(root, state, &mut diagnostics);
    diagnostics
}

fn check_artifacts(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    for artifact in &state.artifacts {
        let path = root.join(&artifact.path);
        if !path.exists() {
            diagnostics.push(Diagnostic::blocking(
                "ARTIFACT_MISSING",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                format!("冻结产物 {} 不存在", artifact.path),
                "恢复该产物或通过回溯重新记录",
            ));
            continue;
        }
        if artifact.stale {
            diagnostics.push(Diagnostic::advisory(
                "ARTIFACT_STALE",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                format!("产物 {} 因上游回溯待复核", artifact.path),
                "复核受影响内容后重新冻结",
            ));
            continue;
        }
        match sha256_file(&path) {
            Ok(digest) if digest == artifact.sha256 => {}
            Ok(_) => diagnostics.push(Diagnostic::blocking(
                "FROZEN_ARTIFACT_MODIFIED",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                format!("冻结产物 {} 在冻结后被修改", artifact.path),
                "回退到该阶段重新冻结，或恢复冻结版本",
            )),
            Err(message) => diagnostics.push(Diagnostic::blocking(
                "ARTIFACT_UNREADABLE",
                Some(&state.topic),
                Some(&artifact.path),
                None,
                message,
                "检查文件权限与编码",
            )),
        }
    }
    if let Some(file) = state.phase.artifact_file() {
        let path = topic_dir(root, &state.topic).join(file);
        if !path.exists() {
            diagnostics.push(Diagnostic::advisory(
                "CURRENT_ARTIFACT_MISSING",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/{file}", state.topic)),
                None,
                format!("当前阶段 {} 的产物 {file} 尚未创建", state.phase),
                "按阶段内容契约创建产物",
            ));
        }
    }
}

fn check_review(state: &State, diagnostics: &mut Vec<Diagnostic>) {
    if state.review.resolved < state.review.blocking {
        diagnostics.push(Diagnostic::advisory(
            "REVIEW_BLOCKING_UNRESOLVED",
            Some(&state.topic),
            None,
            None,
            format!(
                "审查阻断项未闭环：{} 项，已解决 {} 项",
                state.review.blocking, state.review.resolved
            ),
            "逐条回应阻断项并用 record-review 更新解决数量",
        ));
    }
}

fn find_section<'a>(text: &'a str, id: &str) -> Option<&'a str> {
    let marker = format!("### {id}");
    let start = text.find(&marker)?;
    let rest = &text[start + marker.len()..];
    let end = rest.find("\n### ").unwrap_or(rest.len());
    Some(&rest[..end])
}

/// 小节标题中编号之后的名称；`section` 是 `find_section` 返回的、从编号之后开始的文本。
fn heading_name(section: &str) -> Option<&str> {
    let name = section.lines().next()?.trim();
    (!name.is_empty()).then_some(name)
}

/// 字段的值：写在标签同一行，或写成标签下面缩进的子列表（返回子列表第一项）。
fn field_value<'a>(section: &'a str, label: &str) -> Option<&'a str> {
    let mut lines = section.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start_matches(['-', ' ', '*']);
        if let Some(rest) = trimmed.strip_prefix(label)
            && let Some(value) = rest.strip_prefix('：').or_else(|| rest.strip_prefix(':'))
        {
            let value = value.trim();
            if !value.is_empty() {
                return (!value.starts_with("<!--")).then_some(value);
            }
            let nested = lines.clone().find(|next| !next.trim().is_empty())?;
            let item = nested.trim_start();
            if nested.len() > item.len() && item.starts_with('-') {
                let item = item.trim_start_matches(['-', ' ']);
                return (!item.is_empty()).then_some(item);
            }
            return None;
        }
    }
    None
}

/// 需求小节里是否定义了至少一个判定场景，编号形如 `F01-S1`。
fn has_scenario(section: &str, id: &str) -> bool {
    let marker = format!("{id}-S");
    section.match_indices(&marker).any(|(index, _)| {
        section[index + marker.len()..]
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
    })
}

fn collect_ids(text: &str, prefix: &str) -> Vec<String> {
    let marker = format!("### {prefix}");
    text.match_indices(&marker)
        .filter_map(|(index, _)| {
            let rest = &text[index + marker.len()..];
            let id = rest
                .chars()
                .take_while(|character| character.is_ascii_digit())
                .collect::<String>();
            if id.is_empty() {
                None
            } else {
                Some(format!("{prefix}{id}"))
            }
        })
        .collect()
}

fn check_questions(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    let path = topic_dir(root, &state.topic).join("questions.md");
    let Ok(text) = fs::read_to_string(&path) else {
        return;
    };
    let ids = collect_ids(&text, "P");
    for id in &ids {
        let Some(section) = find_section(&text, id) else {
            continue;
        };
        for label in ["服务的决策", "改变决策的答案", "失效条件", "证据依据"] {
            if field_value(section, label).is_none() {
                diagnostics.push(Diagnostic::blocking(
                    "QUESTION_FIELD_MISSING",
                    Some(&state.topic),
                    Some(&format!("docs/topics/{}/questions.md", state.topic)),
                    None,
                    format!("正式问题 {id} 缺少字段：{label}"),
                    "补齐该字段或删除不成立的问题并记录修订",
                ));
            }
        }
    }
}

fn check_requirements(root: &Path, state: &State, diagnostics: &mut Vec<Diagnostic>) {
    let path = topic_dir(root, &state.topic).join("requirements.md");
    let Ok(text) = fs::read_to_string(&path) else {
        return;
    };
    for id in collect_ids(&text, "F")
        .into_iter()
        .chain(collect_ids(&text, "N"))
    {
        let Some(section) = find_section(&text, &id) else {
            continue;
        };
        if heading_name(section).is_none() {
            diagnostics.push(Diagnostic::blocking(
                "REQUIREMENT_NAME_MISSING",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                None,
                format!("需求 {id} 缺少名称"),
                "在编号后写简短名称，例如“### F01 调用标识与结果归属”",
            ));
        }
        for label in ["适用对象", "触发条件", "可观察结果", "前提", "边界", "依据"]
        {
            if field_value(section, label).is_none() {
                diagnostics.push(Diagnostic::blocking(
                    "REQUIREMENT_FIELD_MISSING",
                    Some(&state.topic),
                    Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                    None,
                    format!("需求 {id} 缺少字段：{label}"),
                    "按需求基线内容契约补齐字段；没有前提时写“无”",
                ));
            }
        }
        if !has_scenario(section, &id) {
            diagnostics.push(Diagnostic::blocking(
                "REQUIREMENT_SCENARIO_MISSING",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                None,
                format!("需求 {id} 没有判定场景"),
                "至少写一个判定场景并编号，例如“F01-S1”",
            ));
        }
        if section.contains("design.md") || contains_constraint_ref(section) {
            diagnostics.push(Diagnostic::blocking(
                "REQUIREMENT_MIXES_DESIGN",
                Some(&state.topic),
                Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                None,
                format!("需求 {id} 引用了设计文档或设计约束编号"),
                "需求基线应独立于设计，移除设计引用",
            ));
        }
    }
    for id in collect_ids(&text, "C") {
        let Some(section) = find_section(&text, &id) else {
            continue;
        };
        for label in ["主要依据", "限定"] {
            if field_value(section, label).is_none() {
                diagnostics.push(Diagnostic::blocking(
                    "CONSTRAINT_FIELD_MISSING",
                    Some(&state.topic),
                    Some(&format!("docs/topics/{}/requirements.md", state.topic)),
                    None,
                    format!("设计约束 {id} 缺少字段：{label}"),
                    "按设计约束内容契约补齐字段，无额外限定时写“无补充限定”",
                ));
            }
        }
    }
}

fn contains_constraint_ref(section: &str) -> bool {
    let bytes = section.as_bytes();
    let mut index = 0;
    while index + 1 < bytes.len() {
        if bytes[index] == b'C' && bytes[index + 1].is_ascii_digit() {
            let before_ok = index == 0 || !bytes[index - 1].is_ascii_alphanumeric();
            if before_ok {
                return true;
            }
        }
        index += 1;
    }
    false
}

#[allow(clippy::result_large_err)]
pub fn phase_artifact_ready(root: &Path, state: &State, phase: Phase) -> Result<(), Diagnostic> {
    let Some(file) = phase.artifact_file() else {
        return Ok(());
    };
    let relative = format!("docs/topics/{}/{file}", state.topic);
    let artifact = state
        .artifacts
        .iter()
        .rev()
        .find(|artifact| artifact.stage == phase && artifact.path == relative);
    let Some(artifact) = artifact else {
        return Err(Diagnostic::blocking(
            "ARTIFACT_NOT_FROZEN",
            Some(&state.topic),
            Some(&relative),
            None,
            format!("阶段 {phase} 的产物尚未冻结"),
            "先用 freeze 记录产物摘要",
        ));
    };
    if artifact.stale {
        return Err(Diagnostic::blocking(
            "ARTIFACT_STALE",
            Some(&state.topic),
            Some(&relative),
            None,
            format!("阶段 {phase} 的产物待复核，不能作为交接依据"),
            "复核后重新冻结",
        ));
    }
    match sha256_file(&root.join(&artifact.path)) {
        Ok(digest) if digest == artifact.sha256 => Ok(()),
        Ok(_) => Err(Diagnostic::blocking(
            "FROZEN_ARTIFACT_MODIFIED",
            Some(&state.topic),
            Some(&relative),
            None,
            format!("冻结产物 {} 在冻结后被修改", artifact.path),
            "恢复冻结版本或回退到该阶段重新冻结",
        )),
        Err(message) => Err(Diagnostic::blocking(
            "ARTIFACT_UNREADABLE",
            Some(&state.topic),
            Some(&relative),
            None,
            message,
            "检查文件是否存在",
        )),
    }
}

pub fn upsert_artifact(artifacts: &mut Vec<Artifact>, stage: Phase, path: String, sha256: String) {
    if let Some(existing) = artifacts.iter_mut().rev().find(|item| item.path == path) {
        let revision = if existing.stale || existing.sha256 != sha256 {
            existing.revision + 1
        } else {
            existing.revision
        };
        existing.stage = stage;
        existing.sha256 = sha256;
        existing.revision = revision;
        existing.stale = false;
    } else {
        artifacts.push(Artifact {
            stage,
            path,
            sha256,
            revision: 1,
            stale: false,
        });
    }
}
