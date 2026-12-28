# BabyBrowser Architecture Notes

## Bounded contexts

- `domain`: browser chrome concepts và invariants.
- `application`: commands, reducers và orchestration.
- `ports`: contracts cho UI, engine và persistence.
- `adapters/iced-ui`: Iced renderer + input mapping.
- `adapters/persistence`: filesystem-backed preferences.
- `adapters/cef` (M1): Chromium Embedded Framework integration.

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

`BrowserEngine` cần expose các capability ở mức browser product:

- create/destroy browser surface;
- navigate và cancel navigation;
- back/forward/reload;
- execute script / bind app events khi cần;
- nhận events: title, favicon, loading, address, crash.

Không expose `CefBrowser`, `CefFrame` hoặc raw handles ra ngoài adapter. Application chỉ làm việc với `BrowserId`, `TabId`, URL và event DTOs.

