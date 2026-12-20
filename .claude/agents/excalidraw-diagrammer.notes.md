# Excalidraw 作图经验笔记

作图者在每次任务开始时先读本文件，把已验证有效的做法和踩过的问题直接用上；任务结束后把新发现追加到“经验记录”，只记可复用的事实，不记某张图的具体内容。

## 环境事实（本仓库）

- 仓库根目录就是 Obsidian Vault（`obsidian vault info=path` 返回仓库根）。
- Obsidian Excalidraw 插件的 `.excalidraw.md` 可被 Obsidian 打开并渲染；打开后插件可能自动把文件重存为 ```` ```compressed-json ```` 格式，这是正常的。
- `obsidian dev:screenshot` 输出的临时路径含空格，复制到固定路径时用 glob（如 `obsidian-screenshot-1*.png`）。

## 工具能力记录

- 本会话 `mcp-excalidraw-server` 工具可用：`read_diagram_guide`、`create_element`、`batch_create_elements`、`update_element`、`delete_element`、`describe_scene`、`get_canvas_screenshot`、`export_scene`、`export_to_excalidraw_url` 等。
- `batch_create_elements`：可一次创建 rectangle/text/arrow；rectangle 带 `text` 字段会自动生成绑定的标签文本元素（元素数比传入数量多出这些标签）。rectangle 默认 `roundness: {type: 3}`、`fillStyle: solid`。
- 箭头用 `startElementId` / `endElementId` 绑定节点；返回结果里的 `x`/`y` 是绑定后的起点坐标，`points` 是相对位移，可据此精确算标签位置。移动被绑定的节点后，下一次 describe/export 会重新计算端点。
- `export_scene`：
  - `filePath` 必须在仓库目录内；写到 `/tmp` 会被 "Path traversal blocked" 拒绝（可通过 `EXCALIDRAW_EXPORT_DIR` 改允许目录）。
  - `.excalidraw` 写纯 JSON；`.excalidraw.md` 写 Obsidian 格式（frontmatter `excalidraw-plugin: parsed`、`## Text Elements`、`%%` 包裹的 `## Drawing` ```json 代码块）。
  - 导出的元素数包含 rectangle 自动生成的绑定标签文本。
- `get_canvas_screenshot`：无头 node 渲染，中文用系统字体，可能提示跨机器字形差异；适合快速自检。
- `import_scene`：`filePath` 同样只能在仓库目录内；能读 `## Drawing` 下 ```json 代码块的 `.excalidraw.md`，也能用 `data` 直接传 JSON。元素只给最少字段即可（type、id、x、y、width/height、颜色、`points`、text、fontSize、fontFamily），`export_scene` 会补齐默认字段并量出文本宽高。导入不会补圆角，要自己写 `"roundness": {"type": 3}`。
- `export_to_image`：`filePath` 写到仓库外同样被拒。需要把 PNG 放到 `/tmp` 时，用 `get_canvas_screenshot`（可设 `scale`、`padding`），它返回的图片存在会话的 `tool-results/` 目录，输出里有 `source:` 路径，复制过去即可。
- 箭头和线都接受 `points`（相对起点的折线点），可画直角折线；只给 `width`/`height` 的箭头会被渲染成斜线，不要用。

## 经验记录

### 2026-12-19

- 推荐流程：`read_diagram_guide` → `batch_create_elements` 建节点与文本 → `batch_create_elements` 建绑定箭头 → `describe_scene` 读箭头实际端点 → 建独立文本标签 → `get_canvas_screenshot` 自检并调整 → `export_scene` 写目标 `.excalidraw.md` → `obsidian open` + `obsidian dev:screenshot` 复核。
- 坑：独立 text 元素的 `id` 要用 8 位字母数字（如自定义 `titleTxt`）。若 id 不是 8 位（如 `title`），导出器在 `## Text Elements` 写 `^title`，Obsidian 插件按 8 位块 id 解析失败，会把该段文字混入相邻标签或场景，出现多余重复文本。绑定标签与随机 id 自动是 8 位，无此问题。
- 版式要求“标签不压在箭头上”时，不要用箭头自带的 `text`（会画在线上），改为在线的旁边放独立 text 元素；用导出 JSON 的箭头端点和 `describe_scene` 坐标核对间距。
- 覆盖已被 Obsidian 打开的同名文件后，若画面出现旧状态，执行 `obsidian reload` 再 `obsidian open` 可加载干净的新文件；插件自动重存回 compressed-json 后 `## Text Elements` 只应有一个 ^8 位 id 的标题条目。
- 清理临时文件时若 `rm` 被权限策略拦截，不要改用其他方式绕过；在交付摘要里说明残留文件。探测和脚本一律放 `/tmp` 下的独立目录，不在仓库里建临时文件。（2026-12-20 改写：原先记录的仓库根探测文件已不存在，删去该说明。）

### 2026-12-20

- 字体：rectangle 的 `text`（绑定标签）不吃 `fontFamily`，无头渲染一律手写体。要控制字体就全部用独立 text 元素，自己算居中位置。无头渲染里 `fontFamily: 3` 的文本只要含一个非 ASCII 字符（中文、`、`、`→`）就整段退回系统无衬线；纯 ASCII 才是等宽。所以等宽只用于单独成行的标识符，方法列表用 `, ` 分隔；中英混排的句子统一用 `fontFamily: 2`，两边渲染一致。
- 无头渲染不认独立文本的 `textAlign: center` + `width`，仍从 `x` 起画。居中要自己算：等宽每字符约 0.586 × 字号，中文和全角标点 1 × 字号，Helvetica 的 ASCII 用 PIL 量（`/System/Library/Fonts/Helvetica.ttc`）；行高 1.25 × 字号。
- 元素多（几十个以上）时的做法：在 `/tmp` 写一个生成脚本，按布局常量算坐标，输出最少字段的 `.excalidraw.md` 到目标路径 → `import_scene(mode: replace)` → `get_canvas_screenshot` → 改脚本重来 → 定稿后 `export_scene` 写回同一路径。脚本里顺手做几何自检：文本估算框两两不重叠、文本不越出所属框、线段不穿过无关框、正交线段两两不相交。比逐个 `update_element` 省事，也不用把大段 JSON 贴进工具调用。
- 截图自检要放大看：把 `scale: 2` 的截图用 PIL 裁成几块再读，整图缩略后 14 号字看不清。
- 版式：一列纵向排列的框连到一行横向排列的框，走“右出—上行—横走—下入”的折线时，要不交叉只能让最上面的框连最右边的目标，并占最外侧的通道和最高的横线；顺序反了必然交叉。结构说明里两边的顺序冲突时，调换横排的顺序并在回复里说明。
- 版式：多个不相邻的步骤汇到同一个目标、中间夹着去别处的线时，不要都从同一侧走。把其中一类线改到步骤列另一侧做一条汇总线，绕底部过去；或让其中一条从目标外侧绕一圈进入。同一行既有出口标记又有横向长线时，长线走框的上四分之一，出口标记挂在下半部。
- 入口类的框（对外接口）骑在容器边框上画，外部箭头就不用穿过容器边框和标题文字。
- Obsidian 复核：`obsidian eval` 里用 `app.workspace.getLeavesOfType('excalidraw')` 找到视图，`view.excalidrawAPI.getSceneElements()` 取元素数和各文本的宽度；该 API 上没有 `scrollToContent`。打开后插件会把文件重存为 compressed-json，`## Text Elements` 里每条文本一个 `^` 加 8 位 id。
- 主控明确要求“一张图看全”且节点数超过规模上限时，按主控的要求画，在回复里写明超出上限。
- 修订已有图时复用 `/tmp` 里的生成脚本：先备份脚本，用带 `count == 1` 断言的字符串替换改常量和文案，先关掉 Obsidian 里该文件的标签页（见下一条），重新生成后 `import_scene` → 截图裁块自检 → `export_scene` 写回 → `obsidian open` 复核。副标题加行时把该步骤框加高、上边界上移几像素，其余步骤坐标不动，就不用重排整图。
- 坑：目标文件在 Obsidian 里开着时，直接覆盖磁盘文件会在几秒内被插件用内存里的旧场景写回（compressed-json），随后 `import_scene` 读到的是旧图，元素数相同所以不易察觉。覆盖前先用 `obsidian eval` 把该文件的 excalidraw 叶子 `detach()` 掉；覆盖后 grep 新文案确认落盘，截图里也要认出新文案再交付。（2026-12-20，补充上面 2026-12-19 “覆盖已打开文件”一条：`reload` 只能事后补救，不能防止写回。）
- `obsidian dev:screenshot` 输出的临时路径里分隔用的不是普通空格，而是不换行空格（`\xa0`），`cp` 加引号也找不到文件；用 Python `glob` 或把 `\xa0` 替换成空格后再复制。（2026-12-20，改写上面“路径含空格”一条。）
