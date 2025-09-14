XStreaming Player 四个通道的完整通信格式
1. Message 通道通信格式
握手阶段
客户端发送握手请求:


json
Apply
{
  "type": "Handshake",
  "version": "messageV1",
  "id": "f9c5f412-0e69-4ede-8e62-92c7f5358c56",
  "cv": ""
}
服务器响应握手确认:


json
Apply
{
  "type": "HandshakeAck"
}
配置消息格式
所有配置消息都使用 generateMessage 方法生成，具有统一格式:


json
Apply
{
  "type": "Message",
  "content": "{\"key\":\"value\"}", // JSON字符串
  "id": "41f93d5a-900f-4d33-b7a1-2d4ca6747072",
  "target": "/streaming/path",
  "cv": ""
}
具体配置消息
UI 配置:

Target: /streaming/systemUi/configuration
Content 包含版本和系统UI列表
客户端应用ID:

Target: /streaming/properties/clientappinstallidchanged
Content: { "clientAppInstallId": "c11ddb2e-c7e3-4f02-a62b-fd5448e0b851" }
设备方向:

Target: /streaming/characteristics/orientationchanged
Content: { "orientation": 0 }
触摸输入:

Target: /streaming/characteristics/touchinputenabledchanged
Content: { "touchInputEnabled": true/false }
设备能力:

Target: /streaming/characteristics/clientdevicecapabilities
Content: {}
屏幕尺寸:

Target: /streaming/characteristics/dimensionschanged
Content 包含 horizontal, vertical, preferredWidth, preferredHeight, safeArea 等参数
事务完成消息

json
Apply
{
  "type": "TransactionComplete",
  "content": "{\"Result\":0}",
  "id": "transaction-id",
  "cv": ""
}
2. Control 通道通信格式
授权请求

json
Apply
{
  "message": "authorizationRequest",
  "accessKey": "4BDB3609-C1F1-4195-9B37-FEFF45DA8B8E"
}
游戏手柄连接状态
手柄连接:


json
Apply
{
  "message": "gamepadChanged",
  "gamepadIndex": 0,
  "wasAdded": true
}
手柄断开:


json
Apply
{
  "message": "gamepadChanged",
  "gamepadIndex": 0,
  "wasAdded": false
}
关键帧请求

json
Apply
{
  "message": "videoKeyframeRequested",
  "ifrRequested": true
}
3. Input 通道通信格式
Input 通道使用二进制格式传输数据，通过 InputPacket 类构建数据包。

数据包结构

plainText
Offset  Size    Field           Description
0       2       ReportType      报告类型掩码
2       4       Sequence        序列号
6       8       Timestamp       时间戳
14      ...     Data            具体数据内容
ReportType 掩码值

javascript
Apply
None = 0
Metadata = 1
Gamepad = 2
Pointer = 4
ClientMetadata = 8
ServerMetadata = 16
Mouse = 32
Keyboard = 64
Vibration = 128
Sensor = 256
ClientMetadata 数据格式 (初始化包)

plainText
Offset  Size    Field           Description
14      1       MaxTouchpoints  最大触摸点数
Metadata 数据格式

plainText
Offset  Size    Field           Description
14      1       Count           帧数量
15+     28*N    Frames          元数据帧数组

每个元数据帧 (28 bytes):
Offset  Size    Field                   Description
0       4       serverDataKey           服务器数据键
4       4       firstFramePacketArrivalTimeMs  首帧包到达时间
8       4       frameSubmittedTimeMs    帧提交时间
12      4       frameDecodedTimeMs      帧解码时间
16      4       frameRenderedTimeMs     帧渲染时间
20      4       framePacketTime         帧包时间
24      4       frameDateNow            当前时间
Gamepad 数据格式

plainText
Offset  Size    Field           Description
14      1       Count           游戏手柄帧数量
15+     23*N    Frames          游戏手柄帧数组

每个游戏手柄帧 (23 bytes):
Offset  Size    Field           Description
0       1       GamepadIndex    手柄索引
1       2       ButtonMask      按钮掩码
3       2       LeftThumbXAxis  左摇杆X轴
5       2       LeftThumbYAxis  左摇杆Y轴
7       2       RightThumbXAxis 右摇杆X轴
9       2       RightThumbYAxis 右摇杆Y轴
11      2       LeftTrigger     左扳机
13      2       RightTrigger    右扳机
15      4       PhysicalPhysicality 物理属性
19      4       VirtualPhysicality 虚拟属性
按钮掩码位定义:


plainText
Nexus = 2
Menu = 4
View = 8
A = 16
B = 32
X = 64
Y = 128
DPadUp = 256
DPadDown = 512
DPadLeft = 1024
DPadRight = 2048
LeftShoulder = 4096
RightShoulder = 8192
LeftThumb = 16384
RightThumb = 32768
Pointer 数据格式

plainText
Offset  Size    Field           Description
14      1       Count           触摸事件数量 (固定为1)
15      1       EventCount      触摸点数量
16+     20*M    Events          触摸事件数组

每个触摸事件 (20 bytes):
Offset  Size    Field           Description
0       2       TiltX           倾斜X
2       2       TiltY           倾斜Y
4       1       Pressure        压力值
5       2       Twist           扭转
7       4       Reserved        保留字段
11      4       X               X坐标
15      4       Y               Y坐标
19      1       EventType       事件类型 (1=down, 2=up, 3=move)
Mouse 数据格式

plainText
Offset  Size    Field           Description
14      1       Count           鼠标事件数量
15+     18*N    Frames          鼠标帧数组

每个鼠标帧 (18 bytes):
Offset  Size    Field           Description
0       4       X               X坐标
4       4       Y               Y坐标
8       4       WheelX          滚轮X
12      4       WheelY          滚轮Y
16      1       Buttons         按钮状态
17      1       Relative        相对移动标志
Keyboard 数据格式

plainText
Offset  Size    Field           Description
14      1       Count           键盘事件数量
15+     3*N     Frames          键盘帧数组

每个键盘帧 (3 bytes):
Offset  Size    Field           Description
0       1       Type            类型 (1=Known, 2=VKey, 3=AppCommand)
1       1       Pressed         按下状态 (1=按下, 0=释放)
2       1       KeyCode         键码
4. Chat 通道通信格式
Chat 通道主要用于音频流传输，不使用特定的JSON格式消息。它通过 WebRTC 的音频轨道传输麦克风输入数据。

控制消息
通道本身不发送特定的控制消息，但会接收服务器发送的聊天相关消息。

音频流控制
启动麦克风:

调用 startMic() 方法
请求 getUserMedia 权限
添加音频轨道到 WebRTC 连接
停止麦克风:

调用 stopMic() 方法
从 WebRTC 连接移除音频轨道




Message通道通信格式详解
Message通道使用JSON文本格式进行通信，所有消息都会通过TextEncoder编码为ArrayBuffer进行传输。

1. 握手消息
Handshake消息（客户端发送）


json
Apply
{
  "type": "Handshake",
  "version": "messageV1",
  "id": "f9c5f412-0e69-4ede-8e62-92c7f5358c56",
  "cv": ""
}
HandshakeAck消息（服务端响应） 当服务端接收到Handshake消息后，会回复HandshakeAck消息，触发客户端发送一系列配置消息。

2. 配置消息
在握手成功后，客户端会发送以下配置消息：

UI配置消息


json
Apply
{
  "type": "Message",
  "content": "{\"version\":[0,2,0],\"systemUis\":[10,19,31,27,32,-41]}",
  "id": "41f93d5a-900f-4d33-b7a1-2d4ca6747072",
  "target": "/streaming/systemUi/configuration",
  "cv": ""
}
客户端应用ID变更消息


json
Apply
{
  "type": "Message",
  "content": "{\"clientAppInstallId\":\"c11ddb2e-c7e3-4f02-a62b-fd5448e0b851\"}",
  "id": "41f93d5a-900f-4d33-b7a1-2d4ca6747072",
  "target": "/streaming/properties/clientappinstallidchanged",
  "cv": ""
}
设备方向变更消息


json
Apply
{
  "type": "Message",
  "content": "{\"orientation\":0}",
  "id": "41f93d5a-900f-4d33-b7a1-2d4ca6747072",
  "target": "/streaming/characteristics/orientationchanged",
  "cv": ""
}
触摸输入启用状态消息


json
Apply
{
  "type": "Message",
  "content": "{\"touchInputEnabled\":false}",
  "id": "41f93d5a-900f-4d33-b7a1-2d4ca6747072",
  "target": "/streaming/characteristics/touchinputenabledchanged",
  "cv": ""
}
客户端设备能力消息


json
Apply
{
  "type": "Message",
  "content": "{}",
  "id": "41f93d5a-900f-4d33-b7a1-2d4ca6747072",
  "target": "/streaming/characteristics/clientdevicecapabilities",
  "cv": ""
}
屏幕尺寸变更消息


json
Apply
{
  "type": "Message",
  "content": "{\"horizontal\":1920,\"vertical\":1080,\"preferredWidth\":1920,\"preferredHeight\":1080,\"safeAreaLeft\":0,\"safeAreaTop\":0,\"safeAreaRight\":1920,\"safeAreaBottom\":1080,\"supportsCustomResolution\":true}",
  "id": "41f93d5a-900f-4d33-b7a1-2d4ca6747072",
  "target": "/streaming/characteristics/dimensionschanged",
  "cv": ""
}
3. 事务完成消息
用于响应特定的事务请求：


json
Apply
{
  "type": "TransactionComplete",
  "content": "{\"Result\":0}",
  "id": "transaction_id",
  "cv": ""
}
4. 标题信息消息
当接收到包含/titleinfo的消息时，会从中提取xboxTitleId：


json
Apply
{
  "type": "Message",
  "content": "{\"titleid\":\"hex_title_id\"}",
  "id": "message_id",
  "target": "/titleinfo",
  "cv": ""
}
所有Message通道的消息都遵循相同的结构，包含type、content、id、target和cv字段。content字段通常包含JSON字符串形式的具体数据，target字段指定消息的目标路径。