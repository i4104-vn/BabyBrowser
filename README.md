# BabyBrowser

BabyBrowser là một browser shell native viết bằng Rust, được thiết kế để dùng Chromium Embedded Framework (CEF) làm web runtime trong các giai đoạn tiếp theo.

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
crates/application                use cases và application state
crates/ports                      inbound/outbound ports
crates/domain                     entities, value objects, invariants
```

Chromium/CEF chưa được link trong milestone UI này. `BrowserEngine` đã được định nghĩa ở `crates/ports` để việc tích hợp CEF không làm rò rỉ API engine vào domain hoặc UI.

