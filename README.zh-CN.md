<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/logo-dark.png">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/logo-light.png">
  <img alt="Project Kestrel-Next" src=".github/assets/logo-dark.png" width="680">
</picture>

<p><a href="README.md">English</a> · <b>简体中文</b></p>

<h3>在 Windows 上原生畅玩你自己拥有的 Xbox Series 游戏版本</h3>

没有虚拟机，也没有云串流 —— 一个 <code>kestrel-next.exe</code> 直接在你的电脑独显与 VR 头显上原生运行。

<br><br>

<img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows%2010%20%C2%B7%2011-native-0078D4?style=flat-square&logo=windows11&logoColor=white">
<img alt="Direct3D 12" src="https://img.shields.io/badge/Direct3D%2012-shader%20model%206.6-107C10?style=flat-square">
<img alt="AMD Radeon RX 6000, 7000 and 9000" src="https://img.shields.io/badge/AMD%20Radeon-RX%206000%20%C2%B7%207000%20%C2%B7%209000-ED1C24?style=flat-square&logo=amd&logoColor=white">
<img alt="NVIDIA GeForce RTX 20 to 50" src="https://img.shields.io/badge/NVIDIA%20RTX-20%20%C2%B7%2030%20%C2%B7%2040%20%C2%B7%2050%20series-76B900?style=flat-square&logo=nvidia&logoColor=white">
<img alt="100% Offline" src="https://img.shields.io/badge/离线运行-100%25%20offline-2EA043?style=flat-square">
<img alt="License GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-A42E2B?style=flat-square">
<a href="https://github.com/niansi12580/kestrel-next/releases/latest"><img alt="Download Latest Release" src="https://img.shields.io/badge/下载整合包-latest%20release-2EA043?style=flat-square"></a>

<br><br>
<b><a href="#三步开玩">三步开玩</a></b> ·
<a href="#核心亮点">核心亮点</a> ·
<a href="#配置要求">配置要求</a> ·
<a href="#快捷键与键位">快捷键与键位</a> ·
<a href="#vr-模式上手">VR 模式</a> ·
<a href="#常见问题">常见问题</a>

</div>

<br>

> [!NOTE]
> **纯净开源声明**：本项目基于 `GPL-3.0-or-later` 开源，**不包含任何游戏本体文件、固件密钥或受版权保护的资源**。你需要自备合法拥有的游戏文件；程序全程离线运行，且绝不会修改你的游戏目录。

---

## 三步开玩

1. **下载解压**：前往 [**Releases 页面**](../../releases/latest) 下载最新的 `Kestrel-Next-v*-win64.zip`，解压到固态硬盘（SSD）任意文件夹。
2. **双击启动**：双击 **`start-kestrel-next.cmd`**，首次运行会弹出文件夹选择框，选中你的游戏目录即可一键进入（之后会自动记住路径）：
   - 想要 **一键硬件与环境体检**：双击 **`doctor-kestrel-next.cmd`**
   - 想要 **戴头显玩 6DoF VR 模式**：先开 Virtual Desktop / Quest Link / SteamVR，再双击 **`start-kestrel-next-vr.cmd`**
   - 首次启动默认使用英文。按 **F10 → Picture → Language** 选择 **简体中文**，菜单和性能面板会立即切换，下次启动仍保留你的选择。
3. **游戏内实时调节**：进游戏后随时按 **`F10`** 打开设置菜单（帧率上限、超分、帧生成、光追、FOV、画质预设），按 **`F9`** 查看帧率与显存监控。

---

## 核心亮点

| 特性 | 实际游玩体验 |
| :--- | :--- |
| **解锁 30 帧上限** | 支持 **`60 / 120 / 不限帧率`** 高刷运行；4K 超分下原生可达 `30 ~ 58 FPS`，开启 2x 帧生成可达 **`65 ~ 90+ FPS`**。 |
| **省内存、不爆 8G 显存** | 游戏运行实测仅占 **`5.1 ~ 6.6 GB` 内存**，**16 GB 内存电脑**无需担心爆内存；内置 **8 GB 显卡自动显存保护**，长时间跑图不掉帧。 |
| **A 卡 / N 卡全满血** | 开箱内置 **AMD FSR 4.1.2 / 3.1.6**、**NVIDIA DLSS 4.5**、**Intel XeSS**、帧生成（含高速行车防鬼影）及 **Reflex / Anti-Lag 2** 低延迟。 |
| **光追与间接光照** | 关闭光追时根据场景估算背光面和反射的光照。若启动时已关闭光追，重新开启后请重启游戏。要对比关闭补光的效果，启动前同时设置 `KN_AMBIENT=0` 和 `KN_AMBIENT_SPECULAR=0`。 |
| **真正顺手的 PC 键鼠** | **1:1 零延迟鼠标视角**、**大地图鼠标拖拽平移与滚轮缩放**、**狙击镜滚轮变倍**、**真第一人称驾驶舱视角**、四档独立 FOV（80°–120°），屏幕按键图标自动在键鼠与手柄间切换。 |
| **`F10` 画质工作台 & 一键体检** | 全中文鼠标悬浮/点击/滚轮直控：提供 **4 档一键引擎画质预设**（主机原版 / 高帧优先 / 均衡高画质 / 极致拉满），按分类解锁 **77 项底层画质参数**（阴影、体积雾、水面、视距）及实时**人群/车流密度**与**去景深开关**；自带 `doctor` 一键电脑体检。 |
| **原生 OpenXR 6DoF VR** | 支持 **Quest 2 / 3 / Pro**、**Pico 4 / Ultra**、**SteamVR** 头显：提供第一人称**体感双手骨骼追踪**、**右手柄独立举枪瞄准**（头看左边、手朝右开枪）与 **3D 悬浮透明 HUD**；平时玩 2D 模式完全零开销。 |

---

## 配置要求

| 项目 | 最低配置（1080p 流畅游玩） | 推荐配置（2K / 4K 高画质或 VR） |
| :--- | :--- | :--- |
| **操作系统** | Windows 10（20H1+）或 Windows 11 64 位 | Windows 11 64 位最新版 |
| **显卡 (GPU)** | 支持 DX12 SM 6.6 + 网格着色器：RTX 2060 / RX 6600 或更高 | RTX 4070 / RX 7800 XT / RX 7900 XTX / RX 9070 XT 或更高 |
| **显存 (VRAM)** | **8 GB**（自动开启显存保护；6 GB 可加 `-SeriesS` 参数） | **12 GB 及以上** |
| **处理器 (CPU)** | 支持 AVX2 的 6 核处理器（Intel 10 代 / 锐龙 3000 及以上） | 8 核及以上（锐龙 X3D / Zen 4·5 双 CCD / Intel 13·14 代自动优化） |
| **内存 (RAM)** | **16 GB**（开启系统自动管理虚拟内存） | **32 GB** 双通道内存 |
| **硬盘** | **固态硬盘 (SSD)**（预留约 4 GB 管线缓存空间） | NVMe 固态硬盘 |

---

## 快捷键与键位

### 面板与工具快捷键

| 按键 | 功能 |
| :--- | :--- |
| **`F10`** | 打开 / 关闭 **实时设置菜单**（支持鼠标点击、滚轮与方向键，手柄可同时按 `View + Menu`） |
| **`F9`** | 打开 / 关闭 **帧率、1% Low、CPU/GPU 与显存监控悬浮窗** |
| **`F7` / `V`** | 切换第一人称视角（车内为真驾驶舱方向盘视角） |
| **`F8`** | 切换载具镜头鼠标自动回正模式（开启 / 自动延迟 / 关闭） |
| **`F6`** | 释放或重新锁定鼠标光标 |
| **`[` / `]`** | 实时调低 / 调高鼠标灵敏度 |
| **`Alt + Enter`** | 切换无边框全屏 / 窗口模式 |
| **`F11` · `Ctrl + F11`** | *(仅 VR 模式)* `F11` 一键回正当前坐姿/站姿中心 · `Ctrl + F11` 切换 **沉浸 6DoF ↔ 3D 巨幕** |

### 游戏内默认键鼠操作（可在 `controls.ini` 自定义改键）

| 场景 | 默认按键 |
| :--- | :--- |
| **徒步行动** | `W A S D` 移动 · `Shift` 快跑 · `Space` 跳跃 · `Ctrl` 下蹲 · `Q` 掩体 · `E` 互动 · `F` 上下车 |
| **射击与武器** | `鼠标左键` 射击 · `鼠标右键` 瞄准 · **`开镜时滚轮` 放大/缩小狙击镜倍率** · `R` 换弹 · `Tab` 武器轮盘 |
| **驾驶载具** | `W / S` 油门与刹车 · `A / D` 平滑转向 · `Space` 手刹 · `H` 车灯 · `Ctrl` 收起手机 · `Tab + Q` 切换轮盘页 |
| **大地图交互** | **`鼠标左键/中键按住拖动` 平移地图** · **`滚轮` 围绕光标缩放** · `左键单击` 标点 · `右键` 返回 |
| **飞行与小游戏** | `W / S` 升降油门 · `I J K L`（或小键盘 / `Alt + 鼠标`）控制飞机俯仰滚转与双摇杆小游戏 |

---

## VR 模式上手

1. 先在电脑上启动你的头显串流或运行时（**Virtual Desktop (VDXR)**、**Quest Link** 或 **SteamVR**）。
2. 双击 **`start-kestrel-next-vr.cmd`**（或命令行运行 `.\start-kestrel-next.ps1 -Vr -VrStereo hybrid` 开启混合真双目立体模式）。
3. 戴上头显进入游戏后：
   - 按 **`F11`** 重置正前方视角与身高；按 **`V`** 切换到第一人称即可激活 **6DoF 体感双手与右手柄独立举枪瞄准**。
   - 按 **`F10`** 可随时开关 `VR 显示模式（沉浸 6DoF / 3D 巨幕）`、`VR 悬浮 3D 界面`、`VR 头部视角追踪` 与 `VR 体感双手`。

---

## 常见问题

- **Q：每次启动都要重新编译管线吗？**
  - **A**：不用。启动时会准备本次要用的管线，进度条分开显示「缓存复用」和「新编译」。更换显卡、更新驱动或着色器变动后，可能需要重新编译部分管线。升级时请保留 `cache/` 文件夹。
- **Q：16 GB 内存的电脑需要手动设置吗？**
  - 不用。系统内存不超过 20 GiB 时，默认按需读取预热所需的着色器数据、限制启动阶段的冷编译并发，并使用较小的上传缓冲区。不改变分辨率或光追。可用 `.\start-kestrel-next.ps1 -CompactMemory 0` 对比原内存策略。精简模式下可加 `-UploadGrace`，对反复申请的第三块上传缓冲区延后回收，最后使用后最多保留约 5 秒，内存紧张时仍按原策略收缩。该实验默认关闭。
- **Q：我的存档和配置文件放在哪里？**
  - **A**：全部存放在解压目录下的 `data/`（存档与 `settings.ini`）、`cache/`（着色器缓存）和 `logs/`（日志）中，**完全绿色便携，不碰游戏原目录**。
- **Q：8 GB 显存显卡或者 CPU 压力大的城市场景怎么调更流畅？**
  - **A**：按 `F10` 切到 **`[引擎画质]`** 标签页，把一键预设改为 **`高帧优先 (FPS Boost)`**，或者在 **`[核心设置]`** 里适当调低 `人群密度` / `车流密度`（例如 `65%`）并开启 `FSR 3.1` + `2x 帧生成`，帧率会立刻大幅提升。
- **Q：市中心动态 CPU 稳帧 LOD 已到第 6 档，原生帧率还是不够怎么办？**
  - 在 `F10 → 核心设置` 选好目标原生帧率，再开启 **动态 LOD 视距**（`[picture]` 下的 `adaptive_lod_distance = on`）。这项默认关闭。杂物和草丛已到第 6 档且帧率持续不足时，物体视距才会降到当前绘制距离的 80%、60%（最低缩放值 0.15），帧率回稳后恢复。树木可能突然出现；手动设置的 `lod_scale` 优先。
- **Q：开帧生成后突然持续掉帧，怎么做对照测试？**
  - 保持默认三缓冲，用 `.\start-kestrel-next.ps1 -PacingTrace` 启动，在 F10 中分别开启、关闭帧生成，各跑一次相同路线。对比日志里的 `submission window`（约 5 秒整段）和 `present breakdown`（约 1 秒抽样）。使用内部帧调度时，`pacer deadlines` 记录计划时间与 Present 调用的偏差，不是显示器扫描时间。加 `-ProfileGpu` 可记录 GPU 时间戳，可能影响性能。
- **Q：遇到进不去游戏或闪退怎么排查？**
  - **A**：直接双击 **`doctor-kestrel-next.cmd`**，它会自动检查你的显卡驱动、D3D12 特性、NVIDIA 着色器堆大小、音频设备、内存/虚拟内存及游戏文件完整性，并给出修复建议。如需中文报告，请运行 `doctor-kestrel-next.cmd -Language zh-CN`。

---

## 开源协议与致谢

本项目基于 **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** 协议开源，详见 [LICENSE](LICENSE)。

致谢开源社区的 clean-room 研究与 GPLv3 基础贡献（包括 `larp`、`larp-amd`、`Darner` 及 `larp-vr`）。
