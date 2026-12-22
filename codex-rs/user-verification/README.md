# 原生硬件测试

`tests/hardware.rs` 使用真实持久化的 Secure Enclave 密钥来测试 macOS 提供方：创建并重新加载密钥、验证签名、取消一次身份验证请求，并用同一密钥对新的挑战进行签名。该测试默认被忽略。

请在已录入指纹且屏幕盖打开的、带 Touch ID 的实体 Mac 上运行。使用一个现有的**隔离开发应用**，它需具备有效的 provisioning profile 和 Keychain Sharing 权限（entitlements），并使用其 Apple Development 签名身份。该测试不使用 Wallet 账户，也不会提交购买。同一时间只能运行一个副本；测试会保留 `codex-user-verification-hardware-test` 密钥命名空间供自己使用，并在测试前后删除该命名空间中的密钥。

在仓库根目录下，将 `TEMPLATE_APP` 设置为该已签名的开发 `.app`，将 `SIGNING_IDENTITY` 设置为其签名身份，然后在 Bash 中运行。仅对运行器签名是不够的：测试可执行文件本身也需要该 profile 和 entitlements。

```bash
set -euo pipefail
: "${TEMPLATE_APP:?Set the path to the isolated signed development app}"
: "${SIGNING_IDENTITY:?Set its Apple Development identity}"
run_dir=$(mktemp -d)
app="$run_dir/HardwareTest.app"
(cd codex-rs && cargo build --locked -p codex-user-verification --test hardware \
  --message-format=json) > "$run_dir/build.jsonl"
binary=$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "hardware" and .executable != null) | .executable' "$run_dir/build.jsonl")
mkdir -p "$app/Contents/MacOS"
cp "$binary" "$app/Contents/MacOS/hardware"
cp "$TEMPLATE_APP/Contents/Info.plist" "$app/Contents/Info.plist"
cp "$TEMPLATE_APP/Contents/embedded.provisionprofile" "$app/Contents/embedded.provisionprofile"
/usr/libexec/PlistBuddy -c 'Set :CFBundleExecutable hardware' "$app/Contents/Info.plist"
codesign -d --xml --entitlements - "$TEMPLATE_APP" > "$run_dir/entitlements.plist"
codesign --force --options runtime --entitlements "$run_dir/entitlements.plist" \
  --sign "$SIGNING_IDENTITY" "$app"
codesign --verify --strict "$app"
echo "Test bundle: $app"
"$app/Contents/MacOS/hardware" --ignored --exact \
  persisted_key_signing_cancellation_and_retry --nocapture --test-threads=1
```

第一次提示时使用 Touch ID，然后移开手指。不要触碰**取消**提示，观察它出现并自行关闭。对**重试签名**提示进行一次身份验证。断言通过即验证了两个签名、取消结果以及密钥删除；确认可见的提示已消失则是测试中由操作者负责的部分。过早中断会使测试失败，而不会被计为取消。

如果取消发出十秒后仍未返回，看门狗会以失败状态退出，而不是一直挂起。强制退出后，请停止任何残留的测试进程，并使用同一个已签名的 bundle 删除该保留密钥：

```bash
CODEX_HARDWARE_TEST_CLEANUP=1 "$app/Contents/MacOS/hardware" --ignored --exact \
  persisted_key_signing_cancellation_and_retry --nocapture --test-threads=1
```

该测试覆盖原生提供方，不涉及 app-server 路由、UI 状态、合盖恢复或托管 Wallet 的完成流程。
