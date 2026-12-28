# BabyBrowser

BabyBrowser là một browser shell native viết bằng Rust, với Chromium Embedded Framework (CEF) được tích hợp tùy chọn làm web runtime.

Phiên bản đầu tiên tập trung vào giao diện browser chrome:

- custom titlebar chứa tabs và ba nút điều khiển cửa sổ;
- pinned tabs dạng icon ở bên trái và thao tác đổi vị trí;
- sidebar rail ở cạnh trái;
- drawer nổi trên nội dung trang, trượt từ trái vào;
- chiều rộng drawer có thể thay đổi, được giới hạn tối đa một nửa cửa sổ và ghi nhớ qua các lần chạy.

## Chạy prototype UI

```bash
cargo run -p baby-browser
```

## Chạy với Chromium/CEF

Build binary với adapter CEF thật:

```bash
cargo run -p baby-browser --features cef-runtime
```

Lần build đầu sẽ tải CEF runtime tương ứng với `cef-rs`. Khi phân phối ứng dụng,
hãy đóng gói binary CEF cùng phiên bản Chromium đã pin; trên Linux có thể cần
đặt thư mục thư viện CEF vào `LD_LIBRARY_PATH` hoặc cấu hình `CEF_PATH` theo
hướng dẫn của [`cef-rs`](https://github.com/tauri-apps/cef-rs).

Bản phân phối Linux cần cấu hình `chrome-sandbox` đúng quyền để giữ sandbox
Chromium; không nên tắt sandbox trong production. Môi trường container không có
Wayland/X11 compositor hoặc không cho phép sandbox host sẽ không thể mở cửa sổ
CEF dù binary đã compile thành công.

## Kiểm tra

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Git metadata trong workspace này

Runner hiện cung cấp một thư mục `.git` rỗng và chỉ đọc, vì vậy metadata repository mới được đặt ở `.git-babybrowser/`. Dùng các lệnh Git với explicit work tree:

```bash
git --git-dir=.git-babybrowser --work-tree=. status
git --git-dir=.git-babybrowser --work-tree=. log --oneline
```

## Kiến trúc

Workspace được chia theo hướng Hexagonal + Clean Architecture:

```text
apps/baby-browser                 composition root
crates/adapters/iced-ui           inbound adapter: native UI shell
crates/adapters/persistence       outbound adapter: local preferences
crates/adapters/chromium          outbound adapter: CEF browser engine
crates/application                use cases và application state
crates/ports                      inbound/outbound ports
crates/domain                     entities, value objects, invariants
```

`crates/adapters/chromium` chứa adapter `cef-rs` tùy chọn. Khi bật
`cef-runtime`, CEF chạy ở chế độ off-screen rendering: frame BGRA từ Chromium
được chuyển thành RGBA và hiển thị trong content surface của Iced. CEF types
không đi qua `crates/ports`, còn UI chỉ biết `BrowserEngine` và `BrowserSurface`.

