# BabyBrowser Architecture Notes

## Bounded contexts

- `domain`: browser chrome concepts và invariants.
- `application`: commands, reducers và orchestration.
- `ports`: contracts cho UI, engine và persistence.
- `adapters/iced-ui`: Iced renderer + input mapping.
- `adapters/persistence`: filesystem-backed preferences.
- `adapters/chromium`: Chromium Embedded Framework integration qua `cef-rs`.

## State flow

```text
user input
   ↓
Iced Message
   ↓
application Command
   ↓
domain reducer / outbound port
   ↓
new BrowserWorkspace state
   ↓
Iced view
```

Drawer là overlay state, không phải page navigation state. Vì vậy `sidebar.open` chỉ ảnh hưởng tới lớp overlay; `active_tab` và browser content state vẫn được giữ nguyên.

## CEF integration seam

`BrowserEngine` expose các capability ở mức browser product:

- create/destroy browser surface;
- navigate và cancel navigation;
- back/forward/reload;
- execute script / bind app events khi cần;
- nhận events: title, favicon, loading, address, crash.

`BrowserSurface` bổ sung capability nhận frame OSR cuối cùng của một tab. Iced
chỉ lấy `BrowserFrame` gồm kích thước và RGBA pixels; không biết CEF callback,
`CefBrowser`, `CefFrame` hoặc raw handles. Application chỉ làm việc với `TabId`,
URL và event DTOs.

`CefRuntime` chịu trách nhiệm initialize/execute-process/shutdown. Mỗi tab có
một browser CEF và render handler riêng; render handler ghi frame mới vào registry
đồng bộ để UI lấy trong subscription 60 FPS.

