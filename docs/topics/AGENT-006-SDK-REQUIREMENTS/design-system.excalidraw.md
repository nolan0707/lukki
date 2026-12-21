---
excalidraw-plugin: parsed
tags: [excalidraw]
---

==⚠  Switch to EXCALIDRAW VIEW in the MORE OPTIONS menu of this document. ⚠==


# Excalidraw Data

## Text Elements
AGENT-006 系统总体图 ^e001

调用方角色（宿主应用） ^e003

应用调用方
创建入口与会话；提交、等待、取消、替换 ^e005

审批与回答方
收请求事件；用 Client/Conversation::respond 回复 ^e007

观察与记录方
订阅事件、读取历史、判断缺失信号 ^e009

扩展提供方
声明扩展、读生效集合与信任边界 ^e011

SDK（对外契约，公开） ^e013

Client
open_with / state / 查询 / create_conversation / resume_conversation / close / respond ^e015

Conversation（调用方会话）
id 稳定（SDK 签发）
submit / wait / outcome / subscribe(EventObserver)
history / cancel(grace) / respond / replace ^e017

Subscription / Submission：订阅句柄、提交回执 ^e019

SDK 内部（不公开）
公开序号分配 · 关联覆盖 · 订阅分发 · 回复格式校验
关闭/替换后过滤 · 替换入口状态校验 ^e021

提供方接口（公开，由运行组件实现） ^e023

Engine
start(config)
describe(config) → EngineDescription
open(conversation, events) → ConversationChannel
resume(conversation, events, timeout) → ConversationChannel
shutdown(grace) → CloseOutcome ^e025

ConversationChannel
submit(input_id, input, delivery)
cancel(grace)
respond(request, reply)
history()
replace(successor, events) → 新通道 ^e027

运行组件（三种形态，同一组接口） ^e029

进程内库 ^e031

子进程 ^e033

远程服务 ^e035

会话组件：内部会话实例 A → 内部会话实例 B（压缩、内部重启或缓存替换时更换）
实例标识不出现在公开类型里；更换时通道、回传入口、事件序号都不变 ^e037

调用方会话与内部会话实例的对应 ^e039

Conversation（调用方会话）
id = ConversationId（SDK 签发，存续期间不变）
句柄、订阅、状态由调用方与入口决定 ^e041

ConversationChannel
一个调用方会话 ↔ 一个通道
承接该会话的操作与事件回传 ^e043

内部会话实例（运行组件内部）
有自己的标识与生命周期
可被更换，调用方无感知 ^e045

调用方自己 replace：旧 Conversation 进入 Replaced（F07-S4）；内部实例更换：Conversation 保持 Ready（C01） ^e046

只用公开类型 ^e047

Engine / Channel ^e048

RawEventSink 回传 ^e049

一一对应 ^e050

一一对应 ^e051

%%
## Drawing
```json
[{"id": "e001", "type": "text", "x": 40, "y": 20, "width": 330, "height": 26, "text": "AGENT-006 系统总体图", "originalText": "AGENT-006 系统总体图", "fontSize": 22, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e002", "type": "rectangle", "x": 30, "y": 80, "width": 230, "height": 540, "strokeColor": "#e8590c", "backgroundColor": "#fff4e6", "roughness": 0, "strokeWidth": 2}, {"id": "e003", "type": "text", "x": 45, "y": 92, "width": 165, "height": 19, "text": "调用方角色（宿主应用）", "originalText": "调用方角色（宿主应用）", "fontSize": 15, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e004", "type": "rectangle", "x": 45, "y": 130, "width": 200, "height": 95, "strokeColor": "#e8590c", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e005", "type": "text", "x": 55, "y": 145, "width": 120, "height": 30, "text": "应用调用方\n创建入口与会话；提交、等待、取消、替换", "originalText": "应用调用方\n创建入口与会话；提交、等待、取消、替换", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e006", "type": "rectangle", "x": 45, "y": 250, "width": 200, "height": 95, "strokeColor": "#e8590c", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e007", "type": "text", "x": 55, "y": 265, "width": 120, "height": 30, "text": "审批与回答方\n收请求事件；用 Client/Conversation::respond 回复", "originalText": "审批与回答方\n收请求事件；用 Client/Conversation::respond 回复", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e008", "type": "rectangle", "x": 45, "y": 370, "width": 200, "height": 95, "strokeColor": "#e8590c", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e009", "type": "text", "x": 55, "y": 385, "width": 120, "height": 30, "text": "观察与记录方\n订阅事件、读取历史、判断缺失信号", "originalText": "观察与记录方\n订阅事件、读取历史、判断缺失信号", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e010", "type": "rectangle", "x": 45, "y": 490, "width": 200, "height": 95, "strokeColor": "#e8590c", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e011", "type": "text", "x": 55, "y": 505, "width": 120, "height": 30, "text": "扩展提供方\n声明扩展、读生效集合与信任边界", "originalText": "扩展提供方\n声明扩展、读生效集合与信任边界", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e012", "type": "rectangle", "x": 330, "y": 80, "width": 470, "height": 540, "strokeColor": "#1c7ed6", "backgroundColor": "#e7f5ff", "roughness": 0, "strokeWidth": 2}, {"id": "e013", "type": "text", "x": 345, "y": 92, "width": 180, "height": 19, "text": "SDK（对外契约，公开）", "originalText": "SDK（对外契约，公开）", "fontSize": 15, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e014", "type": "rectangle", "x": 345, "y": 130, "width": 440, "height": 100, "strokeColor": "#1c7ed6", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e015", "type": "text", "x": 355, "y": 145, "width": 120, "height": 30, "text": "Client\nopen_with / state / 查询 / create_conversation / resume_conversation / close / respond", "originalText": "Client\nopen_with / state / 查询 / create_conversation / resume_conversation / close / respond", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e016", "type": "rectangle", "x": 345, "y": 240, "width": 440, "height": 100, "strokeColor": "#1c7ed6", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e017", "type": "text", "x": 355, "y": 255, "width": 265, "height": 60, "text": "Conversation（调用方会话）\nid 稳定（SDK 签发）\nsubmit / wait / outcome / subscribe(EventObserver)\nhistory / cancel(grace) / respond / replace", "originalText": "Conversation（调用方会话）\nid 稳定（SDK 签发）\nsubmit / wait / outcome / subscribe(EventObserver)\nhistory / cancel(grace) / respond / replace", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e018", "type": "rectangle", "x": 345, "y": 350, "width": 440, "height": 70, "strokeColor": "#1c7ed6", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e019", "type": "text", "x": 355, "y": 365, "width": 385, "height": 15, "text": "Subscription / Submission：订阅句柄、提交回执", "originalText": "Subscription / Submission：订阅句柄、提交回执", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e020", "type": "rectangle", "x": 345, "y": 440, "width": 440, "height": 150, "strokeColor": "#868e96", "backgroundColor": "#f8f9fa", "roughness": 0, "strokeWidth": 2}, {"id": "e021", "type": "text", "x": 355, "y": 455, "width": 121, "height": 45, "text": "SDK 内部（不公开）\n公开序号分配 · 关联覆盖 · 订阅分发 · 回复格式校验\n关闭/替换后过滤 · 替换入口状态校验", "originalText": "SDK 内部（不公开）\n公开序号分配 · 关联覆盖 · 订阅分发 · 回复格式校验\n关闭/替换后过滤 · 替换入口状态校验", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e022", "type": "rectangle", "x": 870, "y": 80, "width": 600, "height": 300, "strokeColor": "#2f9e44", "backgroundColor": "#ebfbee", "roughness": 0, "strokeWidth": 2}, {"id": "e023", "type": "text", "x": 885, "y": 92, "width": 255, "height": 19, "text": "提供方接口（公开，由运行组件实现）", "originalText": "提供方接口（公开，由运行组件实现）", "fontSize": 15, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e024", "type": "rectangle", "x": 885, "y": 130, "width": 270, "height": 230, "strokeColor": "#2f9e44", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e025", "type": "text", "x": 895, "y": 145, "width": 120, "height": 90, "text": "Engine\nstart(config)\ndescribe(config) → EngineDescription\nopen(conversation, events) → ConversationChannel\nresume(conversation, events, timeout) → ConversationChannel\nshutdown(grace) → CloseOutcome", "originalText": "Engine\nstart(config)\ndescribe(config) → EngineDescription\nopen(conversation, events) → ConversationChannel\nresume(conversation, events, timeout) → ConversationChannel\nshutdown(grace) → CloseOutcome", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e026", "type": "rectangle", "x": 1185, "y": 130, "width": 270, "height": 230, "strokeColor": "#2f9e44", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e027", "type": "text", "x": 1195, "y": 145, "width": 209, "height": 90, "text": "ConversationChannel\nsubmit(input_id, input, delivery)\ncancel(grace)\nrespond(request, reply)\nhistory()\nreplace(successor, events) → 新通道", "originalText": "ConversationChannel\nsubmit(input_id, input, delivery)\ncancel(grace)\nrespond(request, reply)\nhistory()\nreplace(successor, events) → 新通道", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e028", "type": "rectangle", "x": 870, "y": 415, "width": 600, "height": 240, "strokeColor": "#f08c00", "backgroundColor": "#fff9db", "roughness": 0, "strokeWidth": 2}, {"id": "e029", "type": "text", "x": 885, "y": 427, "width": 240, "height": 19, "text": "运行组件（三种形态，同一组接口）", "originalText": "运行组件（三种形态，同一组接口）", "fontSize": 15, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e030", "type": "rectangle", "x": 885, "y": 460, "width": 180, "height": 60, "strokeColor": "#f08c00", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e031", "type": "text", "x": 895, "y": 475, "width": 120, "height": 16, "text": "进程内库", "originalText": "进程内库", "fontSize": 12, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e032", "type": "rectangle", "x": 1080, "y": 460, "width": 180, "height": 60, "strokeColor": "#f08c00", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e033", "type": "text", "x": 1090, "y": 475, "width": 120, "height": 16, "text": "子进程", "originalText": "子进程", "fontSize": 12, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e034", "type": "rectangle", "x": 1275, "y": 460, "width": 180, "height": 60, "strokeColor": "#f08c00", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e035", "type": "text", "x": 1285, "y": 475, "width": 120, "height": 16, "text": "远程服务", "originalText": "远程服务", "fontSize": 12, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e036", "type": "rectangle", "x": 885, "y": 545, "width": 570, "height": 90, "strokeColor": "#f08c00", "backgroundColor": "#ffffff", "roughness": 0, "strokeWidth": 2}, {"id": "e037", "type": "text", "x": 895, "y": 558, "width": 319, "height": 30, "text": "会话组件：内部会话实例 A → 内部会话实例 B（压缩、内部重启或缓存替换时更换）\n实例标识不出现在公开类型里；更换时通道、回传入口、事件序号都不变", "originalText": "会话组件：内部会话实例 A → 内部会话实例 B（压缩、内部重启或缓存替换时更换）\n实例标识不出现在公开类型里；更换时通道、回传入口、事件序号都不变", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e038", "type": "rectangle", "x": 30, "y": 650, "width": 1440, "height": 190, "strokeColor": "#868e96", "backgroundColor": "#f8f9fa", "roughness": 0, "strokeWidth": 2}, {"id": "e039", "type": "text", "x": 45, "y": 662, "width": 225, "height": 19, "text": "调用方会话与内部会话实例的对应", "originalText": "调用方会话与内部会话实例的对应", "fontSize": 15, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e040", "type": "rectangle", "x": 60, "y": 700, "width": 340, "height": 100, "strokeColor": "#1c7ed6", "backgroundColor": "#e7f5ff", "roughness": 0, "strokeWidth": 2}, {"id": "e041", "type": "text", "x": 70, "y": 715, "width": 209, "height": 45, "text": "Conversation（调用方会话）\nid = ConversationId（SDK 签发，存续期间不变）\n句柄、订阅、状态由调用方与入口决定", "originalText": "Conversation（调用方会话）\nid = ConversationId（SDK 签发，存续期间不变）\n句柄、订阅、状态由调用方与入口决定", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e042", "type": "rectangle", "x": 580, "y": 700, "width": 340, "height": 100, "strokeColor": "#2f9e44", "backgroundColor": "#ebfbee", "roughness": 0, "strokeWidth": 2}, {"id": "e043", "type": "text", "x": 590, "y": 715, "width": 209, "height": 45, "text": "ConversationChannel\n一个调用方会话 ↔ 一个通道\n承接该会话的操作与事件回传", "originalText": "ConversationChannel\n一个调用方会话 ↔ 一个通道\n承接该会话的操作与事件回传", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e044", "type": "rectangle", "x": 1100, "y": 700, "width": 340, "height": 100, "strokeColor": "#f08c00", "backgroundColor": "#fff9db", "roughness": 0, "strokeWidth": 2}, {"id": "e045", "type": "text", "x": 1110, "y": 715, "width": 154, "height": 45, "text": "内部会话实例（运行组件内部）\n有自己的标识与生命周期\n可被更换，调用方无感知", "originalText": "内部会话实例（运行组件内部）\n有自己的标识与生命周期\n可被更换，调用方无感知", "fontSize": 11, "fontFamily": 2, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "roughness": 0}, {"id": "e046", "type": "text", "x": 45, "y": 820, "width": 1066, "height": 17, "text": "调用方自己 replace：旧 Conversation 进入 Replaced（F07-S4）；内部实例更换：Conversation 保持 Ready（C01）", "originalText": "调用方自己 replace：旧 Conversation 进入 Replaced（F07-S4）；内部实例更换：Conversation 保持 Ready（C01）", "fontSize": 13, "fontFamily": 2, "strokeColor": "#c92a2a", "backgroundColor": "transparent", "roughness": 0}, {"id": "e047", "type": "text", "x": 251.5, "y": 282, "width": 72, "height": 16, "text": "只用公开类型", "originalText": "只用公开类型", "fontSize": 12, "fontFamily": 2, "strokeColor": "#495057", "backgroundColor": "transparent", "roughness": 0}, {"id": "e048", "type": "text", "x": 739.0, "y": 202, "width": 192, "height": 16, "text": "Engine / Channel", "originalText": "Engine / Channel", "fontSize": 12, "fontFamily": 2, "strokeColor": "#495057", "backgroundColor": "transparent", "roughness": 0}, {"id": "e049", "type": "text", "x": 745.0, "y": 282, "width": 180, "height": 16, "text": "RawEventSink 回传", "originalText": "RawEventSink 回传", "fontSize": 12, "fontFamily": 2, "strokeColor": "#495057", "backgroundColor": "transparent", "roughness": 0}, {"id": "e050", "type": "text", "x": 466.0, "y": 732, "width": 48, "height": 16, "text": "一一对应", "originalText": "一一对应", "fontSize": 12, "fontFamily": 2, "strokeColor": "#495057", "backgroundColor": "transparent", "roughness": 0}, {"id": "e051", "type": "text", "x": 986.0, "y": 732, "width": 48, "height": 16, "text": "一一对应", "originalText": "一一对应", "fontSize": 12, "fontFamily": 2, "strokeColor": "#495057", "backgroundColor": "transparent", "roughness": 0}]
```
