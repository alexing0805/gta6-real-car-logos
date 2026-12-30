# PengVIn 2.3 自定义皮卡车标

以 [原仓库的 PengVIn 适配 #19](https://github.com/robin00795/gta6-real-car-logos/pull/19) 的 `1cf67da` 为基础。分支保存了可重建的车标源码，生成时读取本机的游戏文件和原版模组。仓库不包含完整游戏资源、预编译车标包或个人配置。

| 车辆 | 改动 | 涉及的模型 |
| --- | --- | --- |
| Ford F-150 Raptor | 前格栅和尾门的 FORD 字形、倒角、侧壁和斜纹，保留居中位置 | `caracara4x4` 的 6 个文件 |
| RAM 3500 | 加宽前格栅字形，增加侧壁和倒角，尾门保持原样 | `bison3800_hi.zft` 和 `bison3800_mid.zft` |

## 从原版重建

在 Linux 上准备 Rust、Cargo、Deno 2、适配版本的本地游戏目录（Xbox 1.0.2.1）和[原版 v2.3 压缩包](https://github.com/robin00795/gta6-real-car-logos/releases/tag/v2.3)里的 `logos.pak`。在本分支仓库根目录运行以下命令，先把前两个路径改成实际路径。输出文件需要是新文件。

```bash
export REAL_CAR_LOGOS_GAME="/path/to/game"
stock="/path/to/original-v2.3/logos.pak"
export REAL_CAR_LOGOS_PAK="$PWD/ford-ram-v2.3.pak"

cargo run --release --locked --manifest-path pengvin/real-car-logos/Cargo.toml \
  -p patch-builder --example pickup-badges -- \
  "$REAL_CAR_LOGOS_GAME" "$stock" "$REAL_CAR_LOGOS_PAK"
```

生成器校验输入版本，重建皮卡补丁，并核对完整输出的 SHA-256。它不覆盖已有文件，不写入游戏目录。Deno 通过标准输入和输出处理模型数据。

| 文件 | SHA-256 |
| --- | --- |
| 原版 v2.3 | `606e2003f27deec8ec0f258cd822816c1b90a5c72e620a723f3cafd4339d86c4` |
| FORD + RAM | `b8401152e5d3198710ae848969f37585d6baa054fd6eab27668972c59da58c70` |

## 单独验证

在同一个终端继续运行。下面的命令将缓存写到临时目录，预留至少 2.3 GB 空间。测试检查模组回读结果，画面表现仍需进入游戏查看。

```bash
test_data="$(mktemp -d)" &&
REAL_CAR_LOGOS_DATA="$test_data" cargo test --release --locked \
  --manifest-path pengvin/real-car-logos/Cargo.toml --lib -- \
  --ignored every_changed_entry_is_read_as_new --nocapture
```

## 用于现有的 PengVIn 2.3 安装

退出游戏和启动器，先备份模组目录中的 `logos.pak` 和对应的 `.pengvin/data/real-car-logos/patches` 目录。把生成的包复制到模组的 `mod.toml` 旁，文件名改为 `logos.pak`。仅替换包不会立即刷新旧缓存。按 [PengVIn 构建说明](../real-car-logos/README.md#build) 在同一个终端执行以下命令，使用默认模组数据目录重新生成缓存。

```bash
cargo build --release --locked --manifest-path pengvin/real-car-logos/Cargo.toml
```

自定义数据目录的用户需要将 `REAL_CAR_LOGOS_DATA` 指向实际使用的模组数据目录。确认启动器已启用 Real Car Logos，再启动游戏。模组更新可能覆盖车标，升级其他版本时请先核对兼容性。恢复时一并还原备份的包和缓存。
