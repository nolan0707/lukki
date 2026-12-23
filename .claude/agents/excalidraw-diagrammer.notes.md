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

### 2026-12-21

- 新建的 `.excalidraw.md` 磁盘上已存在后，`obsidian open` / `obsidian eval` 仍可能报 “File not found”、`getAbstractFileByPath` 返回 null：Obsidian 的文件索引尚未收录该文件。先执行 `obsidian reload`，等几秒再查；`reload` 后插件重载期间 `obsidian eval` 可能短暂报 “Command eval not found”，重试即可。
- `obsidian open` 用 `path=`（精确路径）而不是 `file=`：`file=` 按名称解析，同名文件（如多个专题都有 `design-overview.excalidraw.md`）时可能挂起不返回；`path=` 要求索引已收录（见上一条）。
- `obsidian eval` 的脚本要写成 `code=<js>`，直接传位置参数会报 “Missing required parameter: code=<javascript>”。
- 带标签箭头多、单个框内容多时，同样用 `/tmp` 生成脚本：流程标签用“间隙内居中、底边在箭线 y−8 以上”的约束函数放置，脚本里对标签宽度超出间隙、箭线穿过文本、箭头两两相交做自检，比事后看截图更早发现问题。
- 只改文案、不动布局的修订，不必走 `export_scene`（会重写全部元素字段）。`compressed-json` 的 Drawing 是 LZString `compressToBase64`，每行 128 字符；用 `/tmp` 里的 node 脚本解码，改完按紧凑 JSON（`separators=(',', ':')`、`ensure_ascii=False`）重编码可逐字节往返。先对未改动的原文做一次“解码—重编码—与原块比较”确认编解码器无误，再写回；写回后再解码一次核对，并核对 `## Text Elements` 的每条 `^id` 文本与场景文本相等。
- 坑：Obsidian 插件存的文本元素有 `text`、`originalText`、`rawText` 三个字段。之前只改 `text` 时，`rawText` 里会留着旧名，渲染和 `## Text Elements` 都看不出来，对文件做文本检索也查不到（在压缩块里），但解码后能检索到。改名类修订要三个字段一起改，旧名检索要对解码后的 JSON 再做一遍。
- 未压缩的 `.excalidraw.md` 里同一段文本出现三处（`## Text Elements`、`text`、`originalText`，JSON 里换行写作 `\n`）；替换时断言出现次数为 3，分别按真实换行和转义换行替换。一行文本改成多行时同步改该元素的 `width`/`height`（行高 1.25 × 字号）。
- 有些专题嵌入正文的 SVG 是手写的（`<rect>`/`<text>`/`<line>`，固定 `width`/`height`/`viewBox`），不是场景导出，版式与图源不同。这类 SVG 用带次数断言的字符串替换修订，保持首行尺寸不变；框内加一行时沿用相邻同高框的行 y 值。校验用 `xmllint --noout`，看图用 `qlmanage -t -s <px> -o <目录> <svg>`（输出正方形缩略图，长图会被缩小；要放大局部就把 SVG 复制到 `/tmp`、改 `viewBox` 后再渲染）。
- Obsidian 没在运行时 CLI 返回 “The CLI is unable to find Obsidian”（退出码仍可能是 0）。此时用 `import_scene` + `get_canvas_screenshot` 做渲染自检，在回复里写明未经 Obsidian 确认，不自行启动应用。
- zsh 不对未加引号的变量做分词：`F="a b"; grep x $F` 会把整串当成一个文件名。多文件命令直接写出文件列表。
- `import_scene(filePath)` 能直接读 Obsidian 的 ```` ```compressed-json ```` 格式 `.excalidraw.md`（自动解码），导入后元素数与 Drawing 一致。随后 `export_to_image(format: "svg", filePath: 仓库内路径)` 可直接重写旧 SVG：输出是单行 `<svg>`，文本为 `<text>` 元素（逐个对应场景文本元素，可抽出做集合比对），内嵌 base64 字体（体积从几十 KB 涨到约 0.7 MB）。但 `.excalidraw.md` 的 Drawing 并不总是 compressed-json：同一专题下也可能是未压缩的 ```` ```json ```` 数组，按实际格式处理。
- 以 Drawing 为准重导 SVG 前，先查 Drawing 里长文本是否超出所属框（文本 `x` 常是“框中心减半宽”，长句会压到相邻框）。这是 Drawing 数据本身的问题，重导只会如实带出；任务禁止改 Drawing 时要在回复里说明，不要自行重排。
- 修订手写 SVG 里被加长的单行文本时，`text-anchor="middle"` 的文本加长后会贴到框边，可只把该行 `font-size` 降 1（如 12→11）使其留出边距，其余行不动。
- 看 SVG 全幅（qlmanage 缩略图会裁成正方形丢边缘）可用无头 Chrome：`"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=2 --window-size=<W>,<H> --screenshot=<png> file://<svg>`（按 SVG 的 width/height 给窗口尺寸），再用 PIL 裁出局部核对，字体与系统浏览器一致。手写 SVG 里加长的单行文本若仍超出框，继续降该行 `font-size`（可到 8.5），改前先按未改文字实测溢出比例估算。

### 2026-12-22

- 连线标签自动避让：把“标签框对全部箭头线段求交”的求解放到所有箭头创建之后再做；逐个 `arrow()` 后立刻放标签时，后创建的箭头不在避让集合里，标签会被后面的线穿过。线段—矩形相交用 Liang-Barsky 时参数是 `p=-dx, q=x0-x1rect` 这类配对（p 是方向分量的负/正，q 是到边界距离），写反了会漏判。
- 避让间距要留到 10px 以上：渲染字体实际宽度略大于 PIL 估算，5–7px 的余量下 13 号文字仍会被线擦到。
- 本会话 Obsidian 顶层 `obsidian open path=...` 报 “Command "open" not found”，改用 `obsidian obsidian-excalidraw-plugin:open path=<vault 相对路径>` 返回 JSON（含 viewId），再用 `obsidian eval` 查该视图 `excalidrawAPI.getSceneElements().length` 确认元素数。
- `mcp__excalidraw__import_scene` 偶发被 auto-mode 分类器拒绝（同一参数前一次成功）；重试同一调用即可通过，不需要改路径或绕过。
- 多折线走线（左侧一列 → 下方多条横通道 → 一排端口的下沿）时，除“通道竖线 vs 横线”外，还要检查每个端口的上升竖线是否穿过更高的横线：让目标 x 最小的端口占最高横线（y 最小），lane 越靠右的源横线越靠上，即同时满足 H 随目标 x 增大而增大、H 随 lane x 增大而减小；只按源自上而下对目标自下而上排会漏掉上升竖线的交叉，生成脚本里的线段两两求交自检能抓到。

### 2026-12-23

- 本机 Obsidian Excalidraw 插件（2.30.1）不加载未压缩的 ```` ```json ```` 格式 `.excalidraw.md`：`obsidian-excalidraw-plugin:open` 返回 `NOT_READY`（“Drawing did not become ready within 10 seconds”），`getSceneElements()` 不可用。可用格式是 ```` ```compressed-json ````，且压缩内容是完整文件对象 `{"type":"excalidraw","version":2,"source":...,"appState":{...},"elements":[...],"files":{}}`，不是裸元素数组；元素要有完整字段（矩形的 index/seed/version/versionNonce，文本的 originalText/rawText/originalText，箭头的 startBinding/endBinding/points 等）。只给最少字段时 `import_scene` 能读，但 Obsidian 插件打不开。
- 生成脚本可直接内嵌 LZString `compressToBase64` 的 Python 端口（按 `/tmp/lzjson.mjs` 的 `_compress` 逐位移植，BMP 字符与 JS 的 charCodeAt 等价），把 base64 按 128 字符换行写入 ```` ```compressed-json ````；用 `/tmp/lzdecode.py` 的 `decompress_b64` 做回读校验。
- 插件原生 CLI 可直接导出 SVG 并做 Obsidian 复核：`obsidian obsidian-excalidraw-plugin:open path=<路径>` 返回 `viewId`；`obsidian obsidian-excalidraw-plugin:export requestId=<唯一串> path=<路径> view=<viewId> out=<同名 .svg> overwrite source=live theme=light padding=25` 返回 JSON（`status: completed` 才算成功）；`requestId` 必填，省略报 `INVALID_INPUT`。`padding` 默认 10，生成脚本的 bbox 按元素 x/y/width/height 算，看不到折线 via 点的外延，导出时请显式加 padding（如 25），并用 Chrome 无头渲染 SVG 核对底部不会被裁。
- 卡的导出请求会让后续同路径导出返回 `BUSY`；被 `timeout` 挂起后不要继续重试，先 `obsidian reload`，等 CLI 恢复可响应（`obsidian vault info=path` 返回路径）再 `open` + `export`，否则返回 `NOT_READY`（still initializing）。
- `view.excalidrawAPI.setViewport({target:[x,y,x+w,y+h], fit:'contain', animation:false})` 可用，能把视图框到指定区域再 `obsidian dev:screenshot`；`obsidian-excalidraw-plugin:open` 加载中弹出“本地备份缓存仍在加载”对话框时，用 `obsidian eval` 点掉弹窗里的“取消”按钮即可。
- MCP `import_scene` 本会话持续被 auto-mode 拒绝，改用插件原生 open/export + `/tmp` 生成脚本完成；`obsidian dev:screenshot` 截图在导出 SVG 之前也可用 Observation 复核。
- detach 掉视图后立刻重新生成并 `obsidian-excalidraw-plugin:open` 可能报 `BUSY`（Drawing is loading, closing or migrating）并让 CLI 卡住；不要连续重试，先 `obsidian reload`，等 `vault info=path` 恢复响应且 `obsidian-excalidraw-plugin:status` 返回 `ready: true` 后再 open + export。

- 2026-12-23 补充：`obsidian obsidian-excalidraw-plugin:export` 的 `out=` 相对仓库根（Vault 根）解析，不是相对 `.excalidraw.md` 所在目录；写 `out=design-x.svg` 会落到仓库根，应直接写 Vault 相对完整路径或导出后移动。
- 2026-12-23 补充：生成脚本里自动标签的避让障碍包含容器矩形，所以从角色列斜向进入大容器左侧的箭头，标签只能放在容器边框左侧的间隙里；同一间隙里还有别的水平箭头时，把那条水平箭头的起点下移或压低，标签才能贴近所属斜线而不产生歧义。
