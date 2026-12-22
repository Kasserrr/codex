# Windows 远程环境测试

这个仅限 Bazel 的 `test_codex` 集成测试在固定版本的 Wine 下运行 Windows exec-server 夹具，并覆盖常规的模型工具调用和远程执行路径。

## 运行测试

```sh
bazel test \
  //codex-rs/core/tests/remote_env_windows:smoke-test \
  --test_output=errors
```

不需要系统安装 Wine。每个进程都会获得全新的 `WINEPREFIX` 和隔离的 wineserver。

## 当前限制

- 尚未覆盖 ConPTY/TTY 行为。
- Wine 在运行时加载共享对象和 PE DLL，因此宿主仍必须提供所声明的兼容 glibc 版本。
- 为简单起见，该目标有意仅限 x86-64。如果发现值得测试的 aarch64 特有行为，可以再扩展。
