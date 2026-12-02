# 调研方法与目录约定

`research/` 按资料来源记录事实。这里回答“外部项目做了什么、在哪里可以核对”，不直接给出本项目的最终设计。批量取证前必须有用户确认的 Topic 研究计划，具体关卡见 [`../WORKFLOW.md`](../WORKFLOW.md)。

## 目录

```text
research/
├── README.md
├── sources.md
├── _template/
│   └── case-study.md
├── implementations/       # 开源项目的源码或官方文档研究
│   └── <project>/
└── comparisons/           # 跨项目对比，有实际内容时创建
```

论文、官方文档、博客和演讲可以在 `sources.md` 登记。资料增多后再按类型拆分，不提前建立空目录。新开源项目案例从 [`_template/case-study.md`](_template/case-study.md) 开始。

## 开源项目研究记录

每个项目至少记录：

```text
仓库地址与许可证
研究使用的 commit SHA
调研日期
关联研究计划、问题与范围
计划阅读和实际阅读的文件
构建或运行验证情况
主要发现
尚未验证的问题
关联专题和实验
```

引用源码时使用带 commit SHA 的永久链接。只读过官方文档时，应标记为“文档调研”，不能写成“源码分析”。计划阅读范围不等于实际阅读范围；新增文件或案例时登记它补充的证据和范围影响。

本地源码默认放在仓库根目录的 `external/<project>/`，该目录已被 `.gitignore` 排除。默认只提交研究笔记，不提交第三方完整源码。实验确实需要固定依赖版本时，再选择 Cargo 依赖、submodule 或其他可复现方式。

## 证据类型

| 类型 | 含义 | 记录要求 |
| --- | --- | --- |
| 文档事实 | 固定版本的官方文档明确陈述的内容 | 给出文档永久链接和阅读范围 |
| 源码事实 | 固定 commit 的代码可以直接支持的内容 | 给出文件、符号或行范围和永久链接 |
| 运行事实 | 实际构建、运行或测试得到的结果 | 记录环境、命令、结果和原始输出位置 |
| 推断 | 作者根据证据作出的解释或比较 | 写明依据、适用范围和不确定性 |
| 假设 | 尚未验证、等待实验回答的判断 | 标明所需证据或验证方式 |

关键设计应能回到一手证据。无法交叉验证时保留不确定性，不把相关关系写成因果关系，也不把单个项目的做法当成普遍结论。构建失败、版本差异、限制和无法复现的部分同样需要记录。

## 与专题的关系

多个项目研究可以汇入同一个 Topic：

```text
research/implementations/project-a
research/implementations/project-b
              ↓
topics/AGENT-xxx/01-research.md
```

`01-research.md` 综合这些材料并比较候选方案，不重复粘贴完整阅读笔记。项目选择什么方案，写入 `02-design.md`；验证结果写入 `03-validation.md`。

当前案例：[DeepSeek Harness](implementations/deepseek-harness/README.md)。
