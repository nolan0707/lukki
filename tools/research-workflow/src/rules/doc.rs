use std::path::Path;

use super::markdown::{fence_marker, heading_anchors};
use super::{Evaluation, RuleContext};
use crate::model::Diagnostic;
use crate::snapshot::{is_excluded, relative_path};

pub fn check(context: &RuleContext<'_>) -> Evaluation<Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let paths = context
        .snapshot
        .files
        .keys()
        .filter(|path| {
            path.ends_with(".md")
                && !is_excluded(path)
                && (context.snapshot.contains(path)
                    || context.snapshot.listed_files.contains(*path))
        })
        .cloned()
        .collect::<Vec<_>>();
    for path in paths {
        let Some(bytes) = context.snapshot.bytes(&path) else {
            diagnostics.push(diagnostic(
                context,
                &path,
                None,
                "Git 清单中的 Markdown 文件不存在",
                "恢复文件或移除失效清单项",
            ));
            continue;
        };
        let text = std::str::from_utf8(bytes).map_err(|_| {
            diagnostic(
                context,
                &path,
                None,
                "Markdown 不是有效 UTF-8",
                "将文件转换为 UTF-8 后重新检查",
            )
        })?;
        if !bytes.ends_with(b"\n") {
            diagnostics.push(diagnostic(
                context,
                &path,
                None,
                "文件缺少末尾换行",
                "在文件末尾添加换行",
            ));
        }
        let mut fence: Option<(char, usize, usize)> = None;
        for (index, line) in text.lines().enumerate() {
            let line_number = index + 1;
            if line.ends_with([' ', '\t']) {
                diagnostics.push(diagnostic(
                    context,
                    &path,
                    Some(line_number),
                    "行尾存在空白字符",
                    "删除行尾空格或制表符",
                ));
            }
            if let Some((marker, length)) = fence_marker(line) {
                match fence {
                    None => fence = Some((marker, length, line_number)),
                    Some((current, current_length, _))
                        if current == marker && length >= current_length =>
                    {
                        fence = None;
                    }
                    _ => {}
                }
                continue;
            }
            if fence.is_some() {
                continue;
            }
            for (column, target) in markdown_links(line) {
                check_link(
                    context,
                    &path,
                    line_number,
                    column,
                    &target,
                    &mut diagnostics,
                );
            }
        }
        if let Some((_, _, line)) = fence {
            diagnostics.push(diagnostic(
                context,
                &path,
                Some(line),
                "代码围栏没有关闭",
                "补齐相同类型的代码围栏",
            ));
        }
    }
    Ok(diagnostics)
}

fn check_link(
    context: &RuleContext<'_>,
    source: &str,
    line: usize,
    column: usize,
    target: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut target = target.trim();
    if target.starts_with('<') {
        if let Some(end) = target.find('>') {
            target = &target[1..end];
        }
    } else {
        target = target.split_whitespace().next().unwrap_or_default();
    }
    if target.is_empty() || has_scheme(target) {
        return;
    }
    let decoded = percent_decode(target);
    let (path_part, anchor) = decoded
        .split_once('#')
        .map_or((decoded.as_str(), None), |(path, anchor)| {
            (path, Some(anchor))
        });
    let target_path = if path_part.is_empty() {
        source.to_owned()
    } else {
        let base = Path::new(source).parent().unwrap_or_else(|| Path::new(""));
        let joined = base.join(path_part);
        match relative_path(&context.snapshot.root, &context.snapshot.root.join(&joined)) {
            Ok(path) => path,
            Err(_) => {
                diagnostics.push(diagnostic_at(
                    context,
                    source,
                    line,
                    column,
                    "相对链接越过仓库根目录",
                    "修正链接路径",
                ));
                return;
            }
        }
    };
    if !context.snapshot.contains(&target_path) {
        diagnostics.push(diagnostic_at(
            context,
            source,
            line,
            column,
            &format!("链接目标不存在：{target_path}"),
            "创建目标文件或修正链接",
        ));
        return;
    }
    if let Some(anchor) = anchor.filter(|anchor| !anchor.is_empty()) {
        if !target_path.ends_with(".md") {
            diagnostics.push(diagnostic_at(
                context,
                source,
                line,
                column,
                "非 Markdown 链接不能包含章节锚点",
                "移除锚点或链接到 Markdown 章节",
            ));
            return;
        }
        let Some(Ok(target_text)) = context.snapshot.text(&target_path) else {
            diagnostics.push(diagnostic_at(
                context,
                source,
                line,
                column,
                "无法解析链接目标的 UTF-8 内容",
                "修复目标文档编码",
            ));
            return;
        };
        if !heading_anchors(target_text)
            .iter()
            .any(|candidate| candidate == anchor)
        {
            diagnostics.push(diagnostic_at(
                context,
                source,
                line,
                column,
                &format!("章节锚点不存在：{anchor}"),
                "修正锚点或补充目标章节",
            ));
        }
    }
}

fn markdown_links(line: &str) -> Vec<(usize, String)> {
    let mut result = Vec::new();
    let mut remainder = line;
    let mut offset = 0;
    while let Some(start) = remainder.find("](") {
        let Some(end) = remainder[start + 2..].find(')') else {
            break;
        };
        let column = offset + start + 3;
        result.push((column, remainder[start + 2..start + 2 + end].to_owned()));
        let consumed = start + 2 + end + 1;
        remainder = &remainder[consumed..];
        offset += consumed;
    }
    result
}

fn has_scheme(target: &str) -> bool {
    let Some((scheme, _)) = target.split_once(':') else {
        return false;
    };
    !scheme.is_empty()
        && scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = &value[index + 1..index + 3];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                decoded.push(byte);
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn diagnostic(
    context: &RuleContext<'_>,
    path: &str,
    line: Option<usize>,
    message: &str,
    remediation: &str,
) -> Diagnostic {
    Diagnostic::new(
        "DOC-001",
        Some(context.topic),
        Some(path),
        line,
        message,
        remediation,
    )
}

fn diagnostic_at(
    context: &RuleContext<'_>,
    path: &str,
    line: usize,
    column: usize,
    message: &str,
    remediation: &str,
) -> Diagnostic {
    let mut result = diagnostic(context, path, Some(line), message, remediation);
    result.column = Some(column);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_links_and_decodes_anchors() {
        assert_eq!(
            markdown_links("见 [标题](a%20b.md#章节)。[外](https://example.com)").len(),
            2
        );
        assert_eq!(percent_decode("a%20b"), "a b");
        assert!(has_scheme("https://example.com"));
        assert!(!has_scheme("docs/a.md"));
    }
}
