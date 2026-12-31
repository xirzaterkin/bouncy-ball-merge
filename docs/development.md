# 开发指南

中文 | [English](development.en.md)

## 在电脑上运行和测试

装好 [Rust](https://www.rust-lang.org/tools/install)。Windows 还需要 Visual Studio 生成工具里的“使用 C++ 的桌面开发”，Rust 的安装程序会提示。

```
cargo run --release     # 运行游戏
cargo test --release    # 自动测试，约半分钟
cargo fmt               # 统一代码格式
```

改完规则或物理后一定要跑测试。测试会检查球不会跑出容器、合成和得分正确、旧存档能读、整局游戏能正常结束等。

## 打安卓安装包

要在 Linux 上运行（Windows 可以用 WSL，但还没有试过）。需要的工具写在 [`android/build-apk.sh`](../android/build-apk.sh) 开头。

```
ANDROID_HOME=/安卓SDK的路径 KEYSTORE=/签名密钥的路径 KEYSTORE_PASS=密钥的密码 android/build-apk.sh
```

不写 `KEYSTORE` 时，会自动做一个测试密钥，打出来的包只适合自己试。

- **签名密钥要一直用同一个，密钥和密码都绝不能公开。** 不要把密码写进代码或脚本。手机只允许同一密钥签名的新版覆盖旧版；换了密钥就得先卸载，存档也会丢。
- 每次发布新版，把 `android/AndroidManifest.xml` 里的 `versionCode` 加 1，并改 `versionName`；`Cargo.toml` 里的 `version` 跟着改。在 `CHANGELOG.md` 和 `CHANGELOG.en.md` 写上改了什么。
- 不要改 `package="io.github.xirzaterkin.bouncyballmerge"`。手机靠它认出是同一个程序，改了就变成另一个程序，旧存档读不到。只有发布你自己改的版本时，才要换成你自己的名字。

## 想改某个东西，动哪个文件

| 想改什么 | 动哪里 |
| --- | --- |
| 力度、重力、软硬、冒球快慢、分数倍数 | `src/config.rs` |
| 球和界面的颜色 | `src/draw/style.rs` |
| 按钮的位置和样子 | `src/ui.rs` |
| 界面上的字、翻译 | `src/text/` 里对应语言的文件；用到新的字要更新字体，见下文 |
| 某个皮肤的图案 | 替换 `assets/skins/` 里的图片，或者改 `tools/make_skins.py` 重新生成 |
| 合成时的画面 | `src/draw/burst.rs` |
| 大爆炸的画面 | `src/draw/finale.rs` |
| 声音的大小和音高、震动的轻重 | `src/config.rs` 里“Sound and vibration”一段 |
| 换一个音效 | 替换 `android/res/raw/` 里的同名文件 |
| 游戏的名字 | `android/res/values/strings.xml`（手机上，中文手机用 `values-zh`）和 `src/lib.rs` 的 `TITLE`（电脑窗口） |
| 项目的英文名 | `Cargo.toml` 的 `name`、`README.en.md` 和 `README.ja.md` 的标题、`android/build-apk.sh` 里的安装包文件名 |

### 例一：把新球改成从 1 到 16 里随机

只改 `src/config.rs` 的一个数：`START_LEVELS` 从 4 改成 5。

### 例二：加一个“撤销”按钮

1. `src/game.rs`：在 `Button` 里加一项 `Undo`，在 `press` 里写它做什么，例如换回上一次保存的局面。
2. `src/ui.rs`：在 `buttons` 里给它一个位置，再把它画出来。

编译器会检查 `press` 有没有处理每一个按钮，漏了就编译不过。

### 例三：加一种“炸弹球”

1. `src/world/body.rs`：给球加一个“是不是炸弹”的标记。
2. `src/world/mod.rs`：在 `spawn` 里决定什么时候冒出炸弹球，并在 `Event` 里加一种事件，例如 `BombExploded`。
3. `src/world/physics.rs`：碰到别的球时引爆，记下这个事件。
4. `src/world/save_text.rs`：把标记也存下来，并保证旧存档还能读。
5. `src/feedback.rs` 决定它的声音，`src/draw/scene.rs` 决定它的样子。

### 例四：加一种语言

1. 复制 `src/text/en.rs`，改成新语言的两位代码，例如意大利语是 `it.rs`，翻译里面的字。
2. `src/text/mod.rs`：在开头加一行 `mod it;`，再加进 `LANGUAGES`。漏翻了哪一句，编译就通不过。
3. 按下一节的说明更新字体。现有的三个字体都没有的文字，例如泰文，还要在 `Typeface`、`src/draw/fonts.rs` 和 `tools/make_font.py` 里加一个新字体。
4. 语言菜单正好排满 10 格，再加就要在 `src/ui.rs` 里调整 `language_rect`。

### 例五：加一种皮肤

1. 在 `assets/skins/` 建一个文件夹，放 12 张正方形图片，从 `1.png`、`2.png` 到 `2048.png`。球要占满整张图，不要画数字。大球的图用 640 像素左右就够。
2. `src/draw/skins.rs`：在 `Skin` 和 `SKINS` 里加上它，照着别的皮肤补齐 `code` 和 `pictures`。
3. `src/text/`：在每种语言的 `skins` 里加上名字，再更新字体。漏了哪一种语言，编译就通不过。
4. 皮肤菜单正好排满 4 格，再加就要在 `src/ui.rs` 里调整 `skin_rect` 和下面预览的位置。

只能用自己画的，或者许可允许放进开源项目的图片。

## 容易踩的坑

- **新的字显示不出来**：为了省空间，字体文件只包含用到的字。界面加了新字，要把三个完整字体下载到同一个文件夹，运行 `python3 tools/make_font.py 文件夹`。下载地址写在 `tools/make_font.py` 开头。
- **Java 和 Rust 的函数要对上**：`src/android.rs` 按名字调用 `MainActivity.java` 里的函数。名字或参数个数对不上时，编译不会报错，运行时才闪退。
- **`MainActivity.java` 里的 `setFullScreen` 不能删**：看起来没人用，其实 macroquad 启动时会调用它。
- **macroquad 固定在 0.4.16**：升级前要重新在手机上测试，上面两条都和它的内部做法有关。
- **换了依赖的库**：运行 `python3 tools/make_license_list.py`，更新许可清单。发布安装包时要附上 `THIRD_PARTY_LICENSES.txt` 和 `assets/font-OFL.txt`。
- **存档是不可信的输入**：存档里加新内容时，读取时要检查范围，并在 `src/save.rs` 或 `src/world/tests.rs` 加上测试。
- **定期查漏洞**：运行 `cargo install cargo-audit`，再运行 `cargo audit`，会列出依赖库的已知漏洞。
- **改了说明文档**：中文和英文两份要一起改。主页另外还有日文版。
