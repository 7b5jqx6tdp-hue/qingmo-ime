# librime 数值参考

来源固定为 `rime/librime@7bc3fb0005a03aff1c086611e4d52bb7f6444fdd` 的 `src/rime/algo/dynamics.h`，BSD-3-Clause，许可见仓库 `assets/licenses/librime-LICENSE`。

`python3 tools/qingmo/reference-dynamics.py` 校验 header SHA256，直接使用原始 C++ header，经 clang++ 执行输出 16 组 double 结果；不把 Rust 公式重新写成期望值。覆盖 d<20、d=20、d>20、首次更新、衰减、零量、大 tick、基础概率非零等边界。运行时不依赖 C++。

绝对误差 1e-12 与相对误差 1e-12 在生成夹具前固定；`tests/rime_dynamics.rs` 逐行断言。词典更新/删除生命周期另有 Rust 状态测试，不将其声称为整个 UserDictionary 的同版本 C++ 等价证明。
