# 阶段细则

本目录保存各阶段的细则与操作要求。核心规范见 [`../WORKFLOW.md`](../WORKFLOW.md)；进入某个阶段时只加载对应文件，不需要一次读完所有阶段。验收 rubric 独立放在 [`../rubrics/`](../rubrics/README.md)。

| 阶段 | 细则文件 | 何时加载 |
| --- | --- | --- |
| 取证 | [`evidence.md`](evidence.md) | 登记来源、覆盖方式与未读范围时 |
| 问题校准 | [`questions.md`](questions.md) | 形成或修订正式问题时 |
| 综合 | [`synthesis.md`](synthesis.md)、[`domain-model.md`](domain-model.md) | 建立交互方、后续待办与共用领域模型时 |
| 需求基线 | [`requirements.md`](requirements.md) | 编写、修订或自检需求清单时 |
| 方案设计 | [`design.md`](design.md)、[`domain-model.md`](domain-model.md)、[`contract-verification.md`](contract-verification.md) | 推导设计、建立领域模型、编写契约验证时 |
| 验证 | [`validation.md`](validation.md) | 制定验证计划与记录结果时 |

方向与边界、证伪审查、实现和交付验收的要求写在 [`../WORKFLOW.md`](../WORKFLOW.md) 的阶段表与对应 rubric 中，没有单独的细则文件。
