# BabyBrowser — Product & Engineering Planning

## Mục tiêu

Xây dựng một browser desktop native bằng Rust với Chromium Embedded Framework (CEF) làm web runtime, đồng thời giữ browser chrome là một sản phẩm UI riêng có thể phát triển và kiểm thử độc lập.

## Phạm vi milestone

### M0 — UI shell prototype (đã hoàn thành phần lõi)

- [x] Workspace Rust mới, chia crate theo Hexagonal/Clean Architecture.
- [x] Custom titlebar: brand, tabs, tab mới, ba nút điều khiển.
- [x] Tab state: active, close, pin/unpin, move left/right.
- [x] Sidebar rail ở bên trái.
- [x] Drawer nổi trên trang, mở/đóng từ trái.
- [x] Điều chỉnh chiều rộng drawer; clamp từ 240 px đến 50% chiều rộng viewport.
- [x] Ghi nhớ chiều rộng drawer qua local preferences.
- [x] Kéo cửa sổ từ vùng trống của titlebar; double-click titlebar để maximize.
- [ ] Kéo-thả tab và sidebar item.
- [ ] Animation trượt drawer và hover/pressed states hoàn chỉnh.
- [ ] Visual regression screenshots.

### M1 — Browser engine boundary (đang triển khai)

- [x] Chọn CEF qua dependency `cef-rs` và feature flag `cef-runtime`.
- [x] Tạo `CefBrowserEngine` trong adapter riêng, không đưa CEF types qua port.
- [x] Tạo browser instance theo active tab.
- [x] Dùng CEF off-screen rendering để đưa browser frame vào Iced content surface.
- [ ] Map navigation events, title, favicon, loading progress và history.
- [x] Tách browser subprocess và lifecycle shutdown theo yêu cầu CEF.
- [ ] Thiết lập download/resource/cache directories theo profile.
- [ ] Forward mouse, keyboard, focus và resize events từ Iced vào CEF OSR.

### M2 — Navigation UX

- [ ] Address bar với URL/search parsing.
- [ ] Back, forward, reload/stop, loading indicator.
- [ ] Keyboard shortcuts: Ctrl/Cmd+L, Ctrl/Cmd+T, Ctrl/Cmd+W, Ctrl/Cmd+Shift+T.
- [ ] New-tab page và error page nội bộ.
- [ ] Context menu cho tab: pin, duplicate, close others, move to sidebar.

### M3 — Sidebar & workspace

- [ ] Sidebar items có label, icon, URL/action và thứ tự ổn định.
- [ ] Persist sidebar layout, pinned tabs và active workspace.
- [ ] Drawer focus management, Escape để đóng, click-outside để đóng.
- [ ] Nhiều workspace/profile.
- [ ] Drag handle với keyboard-accessible resize.

### M4 — Production hardening

- [ ] Crash recovery và restore session.
- [ ] Permission prompts, certificate errors, popup policy.
- [ ] Sandboxing/process policy và secure defaults.
- [ ] Packaging cho Linux/Windows/macOS.
- [ ] CI: fmt, clippy, unit tests, integration tests, artifact smoke test.
- [ ] CEF license/notice bundle và update policy.

## Kiến trúc mục tiêu

```text
                 ┌─────────────────────────────┐
                 │       BabyBrowser app       │
                 │     composition root        │
                 └──────────────┬──────────────┘
                                │
       ┌────────────────────────┼────────────────────────┐
       │                        │                        │
┌──────▼──────┐          ┌──────▼──────┐          ┌──────▼──────┐
│ Iced UI     │          │ Application │          │ Persistence │
│ adapter     │──ports──▶│ use cases   │◀──ports──│ adapter     │
└─────────────┘          └──────┬──────┘          └─────────────┘
                                │
                         ┌──────▼──────┐
                         │ Domain      │
                         │ invariants  │
                         └─────────────┘
                                ▲
                         ┌──────┴──────┐
                         │ CEF adapter │  (M1)
                         └─────────────┘
```

### Nguyên tắc dependency

1. Domain không biết UI, filesystem, CEF hay async runtime.
2. Application chỉ điều phối use case và gọi port.
3. Adapter được phép phụ thuộc vào application/ports/domain, không ngược lại.
4. CEF types chỉ xuất hiện trong adapter Chromium.
5. UI render từ state và phát message/command; UI không tự quyết định persistence hay engine lifecycle.

## Quyết định kỹ thuật

### Chromium runtime

CEF là lựa chọn phù hợp cho embedding vì cung cấp browser control và giữ ranh giới giữa host application với Chromium. CEF cũng có browser process/sub-process và các kiểu tích hợp Views hoặc off-screen rendering; do đó cần một adapter riêng và lifecycle rõ ràng.

Giai đoạn đầu nên dùng CEF binary distribution được pin theo version thay vì build toàn bộ Chromium từ source. Việc build Chromium source chỉ nên xem xét khi cần patch Blink/content hoặc custom security policy ở cấp engine.

### UI shell

Iced được dùng cho prototype vì là native Rust UI có state/update/view rõ ràng và có overlay stack cho drawer. Khi CEF adapter được tích hợp, cần chốt một trong hai hướng:

1. CEF native child window đặt dưới lớp chrome UI.
2. CEF OSR (off-screen rendering) để composite browser surface và drawer trong cùng một renderer.

Prototype hiện chọn OSR vì drawer cần nổi trên nội dung Chromium trong cùng một surface. CEF frame được lưu ở adapter và UI poll frame mới qua `BrowserSurface`; bước tiếp theo là forward input/focus/resize events để nội dung web tương tác đầy đủ.

## Rủi ro & cách giảm thiểu

| Rủi ro | Tác động | Giảm thiểu |
|---|---|---|
| CEF binary lớn và khó đóng gói | Cao | Pin version, script tải SDK, kiểm tra checksum, tách artifact khỏi source |
| CEF lifecycle khác UI lifecycle | Cao | `BrowserEngine` port, state machine, integration tests cho shutdown |
| Native child window không composite được drawer | Cao | Spike native embedding sớm; giữ OSR là phương án B |
| Favicon/loading events đến bất đồng bộ | Trung bình | event reducer ở application, idempotent event handling |
| Kéo-thả và resize khó test | Trung bình | domain command thuần + UI interaction tests |
| Chromium security/update burden | Cao | release checklist, version policy, permission defaults, notice bundle |

## Definition of Done cho UI shell

- `cargo check --workspace` thành công.
- Có thể mở/đóng drawer mà nội dung page vẫn giữ nguyên phía dưới.
- Drawer không vượt quá 50% viewport trong reducer.
- Chiều rộng drawer được load/save qua outbound port.
- Pinned tabs nằm bên trái và giữ thứ tự độc lập với unpinned tabs.
- Có test cho clamp width, reorder tab và toggle pin.

