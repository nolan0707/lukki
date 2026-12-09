#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use research_workflow::model::{CliOutput, ObjectVersions, Phase};
use research_workflow::snapshot::{plan_path, read_spec};
use research_workflow::workflow::{self, Request};

pub const TOPIC: &str = "TEST-001";
pub const CASE_PATH: &str = "docs/research/implementations/example/README.md";
pub const CASE_REF: &str = "../../research/implementations/example/README.md";
pub const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

pub struct Fixture {
    _directory: tempfile::TempDir,
    root: PathBuf,
}

impl Fixture {
    pub fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().to_path_buf();
        write(
            &root,
            "Cargo.toml",
            "[workspace]\nmembers = []\nresolver = \"3\"\n",
        );
        write(&root, "docs/WORKFLOW.md", "# 工作流\n\n规范版本：1\n");
        write(
            &root,
            plan_path(TOPIC).as_str(),
            "# 测试计划\n\n| 来源 | 类型 | 理由 | 范围 | 问题 | 状态 |\n| --- | --- | --- | --- | --- | --- |\n| source-one | 源码 | 测试固定版本 | loop | Q1 | 已选择 |\n",
        );
        write(
            &root,
            "docs/research/sources.md",
            "# 来源索引\n\n- source-one：测试来源。\n",
        );
        write(&root, CASE_PATH, valid_case());
        write(
            &root,
            "docs/topics/TEST-001/control/sources.json",
            &valid_sources(),
        );
        write(
            &root,
            "docs/topics/TEST-001/01-research.md",
            valid_research(),
        );
        // The initial pending fixture must not require later research documents.
        fs::remove_file(root.join("docs/topics/TEST-001/01-research.md")).unwrap();
        fs::remove_file(root.join("docs/topics/TEST-001/control/sources.json")).unwrap();
        fs::remove_file(root.join(CASE_PATH)).unwrap();
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success());
        Self {
            _directory: directory,
            root,
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn write(&self, path: &str, content: &str) {
        write(&self.root, path, content);
    }

    pub fn init(&self) -> CliOutput {
        let output = workflow::execute(
            &self.root,
            &Request::Init {
                topic: TOPIC.to_owned(),
            },
        );
        assert_eq!(output.result, "accepted", "{output:?}");
        assert_eq!(output.phase, Some(Phase::PendingConfirmation));
        output
    }

    pub fn confirm_plan(&self, event_id: &str) -> CliOutput {
        let status = workflow::status(&self.root, TOPIC);
        let hash = status
            .object_versions
            .get("plan_sha256")
            .unwrap()
            .to_owned();
        let output = workflow::execute(
            &self.root,
            &Request::ConfirmPlan {
                topic: TOPIC.to_owned(),
                event_id: event_id.to_owned(),
                expected_revision: status.revision.unwrap(),
                expected_plan_sha256: hash,
            },
        );
        assert_eq!(output.result, "accepted", "{output:?}");
        output
    }

    pub fn add_valid_research(&self) {
        self.write(CASE_PATH, valid_case());
        self.write(
            "docs/topics/TEST-001/control/sources.json",
            &valid_sources(),
        );
        self.write("docs/topics/TEST-001/01-research.md", valid_research());
    }

    pub fn submit_review(&self, event_id: &str) -> CliOutput {
        let status = workflow::status(&self.root, TOPIC);
        workflow::execute(
            &self.root,
            &Request::SubmitReview {
                topic: TOPIC.to_owned(),
                event_id: event_id.to_owned(),
                expected_revision: status.revision.unwrap(),
            },
        )
    }

    pub fn enter_review(&self) -> ObjectVersions {
        self.init();
        self.confirm_plan("plan-1");
        self.add_valid_research();
        let output = self.submit_review("review-1");
        assert_eq!(output.result, "accepted", "{output:?}");
        assert_eq!(output.phase, Some(Phase::ResearchReview));
        output.object_versions
    }

    pub fn current_research_hash(&self) -> String {
        workflow::status(self.root(), TOPIC)
            .object_versions
            .get("research_sha256")
            .unwrap()
            .to_owned()
    }

    pub fn spec_hash(&self) -> String {
        read_spec(&self.root).unwrap().sha256
    }
}

pub fn codes(output: &CliOutput) -> Vec<&str> {
    output
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect()
}

pub fn valid_sources() -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "schema_version": 1,
        "topic": TOPIC,
        "sources": [{
            "source_id": "source-one",
            "case_path": CASE_REF,
            "coverage": "fixed_version_tree",
            "material_types": ["source"],
            "commit": COMMIT,
            "tree_paths": ["src/loop/"],
            "catalog_url": null,
            "catalog_read_at": null,
            "selection_reason": null,
            "candidates": [{
                "locator": "src/loop/lib.rs",
                "disposition": "adopted",
                "reading_ref": format!("{CASE_REF}#实际阅读记录"),
                "reason": null
            }],
            "gaps": [],
            "outcome": "complete"
        }]
    }))
    .unwrap()
        + "\n"
}

pub fn valid_case() -> &'static str {
    "# 测试案例\n\n- source_id：source-one\n- 调研日期：2026-12-06\n\n## 实际阅读记录\n\n| 文件或文档 | 阅读范围 | 证据类型 | 事实 |\n| --- | --- | --- | --- |\n| src/loop/lib.rs | 全文 | 源码事实 | 固定版本中的循环行为。 |\n"
}

pub fn valid_research() -> &'static str {
    "# 测试调研\n\n<!-- research-workflow: research-sources -->\n| 来源 | 固定源码版本 | 动态资料读取日期 | 覆盖方式 | 覆盖结论 | 覆盖缺口 | 实际阅读范围 | 证据类型 | 支持的结论 |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |\n| source-one | 0123456789abcdef0123456789abcdef01234567 | 不适用：固定源码版本定位 | 固定版本路径核对 | 已完成计划内覆盖 | 无补充缺口 | src/loop/lib.rs 全文 | 源码事实 | 测试结论 |\n\n## 问题\n\n| 编号 | 问题 |\n| --- | --- |\n| P01 | 如何避免旧确认复用？ |\n\n## 需求\n\n| 编号 | 需求名称 | 初步分类 | 候选需求 | 实例化示例 | 主要依据 | 限定 |\n| --- | --- | --- | --- | --- | --- | --- |\n| F01 | 核对当前计划版本后接受确认 | 最小必需 | 当用户确认计划时，工具核对当前计划哈希并记录结果。 | 输入当前哈希和状态版本，执行确认后可观察到调研阶段。 | [案例](../../research/implementations/example/README.md#实际阅读记录) | 无补充限定 |\n"
}

fn write(root: &Path, path: &str, content: &str) {
    let target = root.join(path);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, content).unwrap();
}
