# 调研方法与目录约定

`research/` 按资料来源记录事实。这里回答“外部项目做了什么、在哪里可以核对”，不直接给出本项目的最终设计。

## 目录

```text
research/
├── README.md
├── sources.md
├── implementations/       # 开源项目的源码或官方文档研究
│   └── <project>/
└── comparisons/           # 跨项目对比，有实际内容时创建
```

论文、官方文档、博客和演讲可以在 `sources.md` 登记。资料增多后再按类型拆分，不提前建立空目录。

## 开源项目研究记录

每个项目至少记录：

```text
仓库地址与许可证
研究使用的 commit SHA
调研日期
研究问题与范围
实际阅读的文件
构建或运行验证情况
主要发现
尚未验证的问题
关联专题和实验
```

引用源码时使用带 commit SHA 的永久链接。只读过官方文档时，应标记为“文档调研”，不能写成“源码分析”。

本地源码默认放在仓库根目录的 `external/<project>/`，该目录已被 `.gitignore` 排除。默认只提交研究笔记，不提交第三方完整源码。实验确实需要固定依赖版本时，再选择 Cargo 依赖、submodule 或其他可复现方式。

## 事实与判断

研究笔记中区分：

| 类型 | 写法 |
| --- | --- |
| 可核对事实 | 给出源码、文档或运行结果链接 |
| 作者判断 | 说明推断依据和适用范围 |
| 未验证假设 | 标明需要哪个实验或专题确认 |

不要只记录成功案例。构建失败、版本差异、限制和无法复现的部分也有研究价值。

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
