# Rust 标准库与 API Guidelines 的 trait 设计范式

## 基本信息

- 项目名称：Rust 标准库（`core`、`alloc`、`std`）与 Rust API Guidelines
- 仓库地址：https://github.com/rust-lang/rust
- 许可证：MIT 或 Apache-2.0
- commit SHA：`0ef1bc386059596dada8fb65b50425aab2ea637a`（`rustc 1.100.0`，本机工具链随附的 `rust-src`）
- 调研日期：2026-12-20
- 关联 Topic：[AGENT-006 SDK 需求调研](../../../topics/AGENT-006-SDK-REQUIREMENTS/evidence.md)
- source_id：`rust-std`
- 状态：已完成（指下列定向选读完成，不表示标准库或 API Guidelines 已完整覆盖）

## 研究问题与范围

本笔记只回答一个设计问题：一个由外部实现、由本项目代码驱动的接口，在 Rust 里应该怎样划分和命名 trait。它服务 AGENT-006 的提供方接口设计，不回答 SDK 的问题域问题（P01—P11），也不改变这些问题的结论。

非目标：异步 trait、`tower`/`tokio` 等第三方库的抽象、宏和泛型关联类型的细节、性能测量。SOLID 不是 Rust 官方资料中的术语，本笔记只记录标准库的事实，与 SOLID 的对应关系写在“推断”一节。

## 来源与覆盖记录

| 资料 | 版本或读取日期 | 覆盖方式 | 实际阅读范围 |
| --- | --- | --- | --- |
| 标准库源码 | commit `0ef1bc38…`，本机 `rust-src` | 固定版本路径核对，定向选读 | 下表列出的 trait 定义：声明行、必须实现的方法、提供的方法、supertrait、相关 blanket impl；`Read`、`BuildHasher` 的文档注释 |
| [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) | 动态文档，读取日期 2026-12-20，无固定 commit | 定向选读 | `naming`、`flexibility`、`future-proofing`、`predictability` 四页的条目标题；C-OBJECT、C-SEALED、C-WORD-ORDER 正文 |
| [Rust 1.86.0 发布说明](https://blog.rust-lang.org/2025/04/03/Rust-1.86.0/) | 2025-04-03 发布，读取日期 2026-12-20 | 定向选读 | “Trait upcasting”一节 |

未读：API Guidelines 的其余页面（`interoperability`、`documentation`、`type-safety` 等）；标准库中未列出的 trait；Rust 1.0 时期的风格指南只取到目录，没有读到关于 trait 命名的条文。没有找到官方的“trait 命名规则”，下文关于命名的内容是对已读 trait 名称的观察，不是规范条文。

## 源码事实

路径相对 `library/`，行号对应上面的 commit。

| trait | 位置 | 必须实现 | 提供的方法 | 关系 |
| --- | --- | --- | --- | --- |
| `Read` | `alloc/src/io/read.rs` 87—716 | `read` 与 `read_buf` 至少实现一个（86 行 `rustc_must_implement_one_of`） | 其余 13 个，如 `read_to_end`、`read_exact`、`by_ref`、`take` | — |
| `Write` | `core/src/io/write.rs` 52—367 | `write`、`flush` | 6 个，如 `write_all`、`write_fmt`、`by_ref` | — |
| `Seek` | `core/src/io/seek.rs` 29—176 | `seek` | 4 个，如 `rewind`、`stream_position` | 与 `Read`、`Write` 互不依赖 |
| `BufRead` | `alloc/src/io/buf_read.rs` 57—428 | `fill_buf`、`consume` | 6 个，如 `read_line`、`lines` | `BufRead: Read` |
| `Iterator` | `core/src/iter/traits/iterator.rs` 42 起 | `next`（78 行） | 其余全部是提供的方法；文件中 `Self: Sized` 出现 72 次 | — |
| `DoubleEndedIterator` | `core/src/iter/traits/double_ended.rs` 44 | `next_back` | 6 个 | `: Iterator` |
| `ExactSizeIterator` | `core/src/iter/traits/exact_size.rs` 86 | 无 | `len`、`is_empty` | `: Iterator` |
| `FusedIterator` | `core/src/iter/traits/marker.rs` 32 | 无方法 | — | `: Iterator`，只作标记 |
| `IntoIterator` | `core/src/iter/traits/collect.rs` 283 | `into_iter` | — | 产出 `Iterator` |
| `Hash` | `core/src/hash/mod.rs` 185 | — | — | 被哈希的值实现 |
| `Hasher` | `core/src/hash/mod.rs` 312—554 | `finish`、`write` | 14 个 `write_*` | 持有一次哈希的状态 |
| `BuildHasher` | `core/src/hash/mod.rs` 637—704 | `build_hasher` | `hash_one` | 产出 `Hasher` |
| `Wake` | `alloc/src/task.rs` 95—111 | `wake` | `wake_by_ref` | — |
| `fmt::Write` | `core/src/fmt/mod.rs` 123—245 | `write_str` | `write_char`、`write_fmt` | 与 `Display`（1187 行）、`Debug`（1053 行）分开 |

其他事实：

- `BuildHasher` 的文档注释说明它为每个键创建 `Hasher`，“since `Hasher`s contain state”（`core/src/hash/mod.rs` 637 行 trait 声明前的文档注释）。工厂与带状态的产物是两个 trait。
- 转发实现：`impl<R: Read + ?Sized> Read for &mut R`（`alloc/src/io/impls.rs` 20 行）、`for Box<R>`（95 行），`impl<W: Write + ?Sized> Write for &mut W`（`core/src/io/impls.rs` 22 行），`impl<I: Iterator + ?Sized> Iterator for &mut I`（`iterator.rs` 4260 行）。`Into` 由 `From` 的 blanket impl 得到（`core/src/convert/mod.rs` 769 行）。
- 一组只读事实用值类型返回：`File::metadata()` 返回 `Metadata` 结构体（`std/src/fs.rs` 202、1142 行），`Metadata` 上有 9 个公开读取方法，而不是在 `File` 的 trait 上逐项增加方法。
- 平台专有能力用独立的扩展 trait 表达：`std/src/os/unix/fs.rs` 的 `FileExt`（27 行）、`MetadataExt`（554 行）、`OpenOptionsExt`（487 行）等。
- 已读 trait 的名称是能力动词或承担者名词：`Read`、`Write`、`Seek`、`Wake`、`Iterator`、`Hasher`、`BuildHasher`。扩展 trait 用 `Ext` 后缀。已读范围内没有用架构位置词（如 Port、Adapter、Interface）命名的 trait。

## 运行验证

- `rustc 1.100.0` 本地编译检查：`trait Obs { async fn on_item(&self, x: u32); }` 用作 `Box<dyn Obs>` 时报 `E0038`，trait 不是 dyn 兼容的，因为方法 `on_item` 是 `async`。同步方法 `fn on_item(&mut self, item: &T) -> Result<(), String>` 的 trait 可作对象使用。
- 标准库源码中 `core/src/future/` 与 `core/src/task/` 只定义 `Future`、`IntoFuture`、`Wake` 等基础 trait 与 `Poll`，没有异步执行器；`std::task` 同样只导出任务相关类型，执行器由第三方运行时提供（定向核对目录与公开导出，未读取全部文件）。

## 文档事实

- C-OBJECT：“Traits are object-safe if they may be useful as a trait object”。正文要求在设计 trait 时先决定它用作对象还是泛型约束；用作对象时方法收发 trait 对象而不用泛型，可用 `where Self: Sized` 把个别方法排除在对象之外。举例为 `io::Read`、`io::Write` 常用作对象，`Iterator` 用 `Self: Sized` 保留对象用法。
- C-SEALED：“Sealed traits protect against downstream implementations”。只打算在本 crate 实现的 trait 用私有 supertrait 封闭，此后增加方法不算破坏性变更；应在文档中说明该 trait 不供外部实现。
- C-GENERIC：“Functions minimize assumptions about parameters by using generics”。
- C-CTOR：“Constructors are static, inherent methods”。
- C-WORD-ORDER：“Names use a consistent word order”，要求与 crate 内和标准库同类名称的词序一致。
- C-STRUCT-PRIVATE、C-NEWTYPE-HIDE：结构体字段私有，用 newtype 隐藏实现细节。
- Rust 1.86.0 起，trait 对象可以向上转换到 supertrait 的对象，`Arc<dyn Trait>` 可转换为 `Arc<dyn Supertrait>`。

## 运行验证

未运行。全部是源码与文档的静态阅读。

## 推断

以下是调研推断，不是来源条文：

1. **一个 trait 只承担一种能力**。`Read`、`Write`、`Seek` 各自独立，需要多种能力的地方用约束组合（`Read + Seek`），而不是定义一个包含全部操作的 trait。这对应单一职责和接口隔离：实现者只实现自己具备的能力，使用者只依赖自己用到的能力。
2. **必须实现的方法尽量少，便利方法作为提供的方法**。上表中必须实现的方法都是 0—2 个。新增提供的方法不要求实现者改动，这对应开闭。
3. **能力的细化用 supertrait**（`BufRead: Read`、`DoubleEndedIterator: Iterator`），不在基础 trait 里放“可能不支持”的方法。适用条件是能力在编译期可知；能力要到运行期才知道时，这个手法不直接适用。
4. **工厂与带状态的产物分成两个 trait**（`BuildHasher` 与 `Hasher`、`IntoIterator` 与 `Iterator`）。产物持有自己的状态，方法不需要再带“作用于哪一个”的键参数。
5. **一组只读事实用值类型返回**（`Metadata`），不为每个事实在 trait 上加一个方法。
6. **抽象由使用方定义**。`Hasher`、`Wake` 都定义在使用它们的一侧（哈希表、任务调度），由外部实现。这对应依赖倒置。
7. **名称说能力或承担者**，不说它在架构中的位置。
8. **先决定用作对象还是泛型约束**（C-OBJECT）。由组合根在运行期选择实现、需要异构替换时用对象；多个小 trait 要合成一个对象时，可定义一个以它们为 supertrait 的组合 trait，并用 blanket impl 自动实现，1.86 起还可以向上转换到单个能力。

## 失败、差异与限制

- 标准库的 trait 多数面向同步、单所有者的值；跨线程共享、回调与事件回传的接口形态不在已读范围内。
- 第 3 条在能力由运行期报告时不适用，此时仍要用返回值表达不支持。
- 没有读到官方的 trait 命名条文，第 7 条只是对已读名称的观察。
- 未比较 `dyn` 与泛型的性能。

## 范围变化与停止

本笔记是 AGENT-006 设计阶段的补证，新增来源 `rust-std`，只服务提供方接口的设计问题，不新增研究问题。停止理由：已读事实足以支持上面八条推断，继续阅读同类 trait 不会改变结论。
