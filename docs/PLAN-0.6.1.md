# Smooth 0.6.0 — Kế hoạch nâng cấp tùy chỉnh Taskbar

27 thg 12, 2026 · @WWAN

## Tóm tắt và hiện trạng

Nên làm theo thứ tự: an toàn cấu hình, bố cục, thư mục và biểu tượng, preset rồi quy tắc ngữ cảnh. Giao diện sáng tối có thể làm song song.

Mã nguồn hiện đã mang số 0.6.0 (`Cargo.toml`, `CHANGELOG.md`). Kế hoạch này coi đó là nền và phát hành phần nâng cấp dưới số **0.6.1**.

| Hạng mục | Đã có | Còn thiếu |
| --- | --- | --- |
| Căn lề | Cả hàng đảo nằm giữa; mép trên hoặc dưới | Căn trái, phải; ghim pill giữa màn hình |
| Thu gọn | Cỡ Small (0,88); tự bỏ widget khi chật; nút More apps | Mật độ gọn; thu từng đảo; xem lại đảo bị ẩn |
| Thư mục | Không có | Nhóm ứng dụng trên thanh và trong Start |
| Biểu tượng | Đổi ảnh từng app (`bar.icons`, lưu đường dẫn gốc) | Sao lưu ảnh, gói icon, biến thể sáng/tối |
| Preset | Không có | Lưu, áp dụng, xuất, nhập |
| Quy tắc ngữ cảnh | Ẩn thanh khi bị che; nhường game | Quy tắc do người dùng đặt |
| Sáng tối | Dark, Light, theo Windows; accent từ hình nền | Lịch chuyển, tùy chỉnh riêng từng chế độ, High Contrast |

Kế hoạch dựa trên việc đọc mã; chưa build hay chạy thử trên Windows.

## Kiến trúc và mô hình cấu hình

Việc phải làm trước tiên là tách **cấu hình người dùng** (được lưu) khỏi **cấu hình hiệu lực** (đang hiển thị). Hiện `App::set` sửa thẳng `st.cfg` rồi ghi `config.toml`; nếu quy tắc ngữ cảnh đi cùng đường đó, nó sẽ ghi đè lựa chọn của người dùng.

- `base`: nội dung `config.toml`.
- `overlay`: preset do quy tắc đang chọn, mọi trường đều là `Option`.
- `st.cfg = resolve(base, overlay)`: hàm thuần trong `core`, có test. Phần còn lại của shell vẫn đọc `st.cfg` như cũ.

Luồng cấu hình: `base` (config.toml, được lưu) + `overlay` (preset do quy tắc chọn) → `resolve()` trong `core` → `st.cfg` (đang hiển thị).

base · config.toml, được lưu\
overlay · preset do quy tắc chọn\
resolve() · hàm thuần trong core\
st.cfg · bố cục và màu đang hiện

### Tương thích khi quay về bản cũ

`update.rs` tự quay về bản cũ nếu bản mới khởi động lỗi, nên cấu hình 0.6.1 phải an toàn với 0.6.0:

- 0.6.0 bỏ qua khóa lạ khi đọc, nhưng lần lưu kế tiếp sẽ **xóa** chúng.
- Một biến thể `Island` mới trong `bar.order` làm 0.6.0 mất toàn bộ thứ tự đảo, trở về mặc định.

Vì vậy:

1. Trước lần lưu đầu tiên của 0.6.1, chép `config.toml` thành `config.v06.toml`.
2. Để dữ liệu mới ở tệp riêng: `folders.toml`, `rules.toml`, `presets\*.toml`, mỗi tệp có `version = 1`.
3. Không thêm biến thể `Island`; nút tràn và mọi điều khiển mới vẽ ngoài `order`.
4. Ghi tệp bằng `store::write_atomic` sẵn có; tệp hỏng được giữ lại như `config.broken.toml`.

## Bố cục Taskbar: căn lề, thu gọn, cân đối 2 bên

Phần lớn thay đổi nằm ở hai tệp `core/src/layout.rs` và `shell/src/layout.rs`. Mặc định giữ nguyên như 0.6.0, người dùng cũ không thấy gì khác.

```toml
[bar]
align = "center"      # left | center | right
balance = "row"       # row | pill | edges
density = "normal"    # normal | compact
collapsed = []        # các đảo chỉ hiện biểu tượng
```

### Căn lề và cân đối

| Chế độ | Cách đặt | Khi pill đổi bề rộng |
| --- | --- | --- |
| `row` + `align` | Cả hàng dồn trái, giữa hoặc phải | Các đảo phía sau (hoặc cả hàng) dịch theo |
| `pill` | Tâm pill trùng tâm màn hình; hai nhóm bám hai bên | Chỉ đảo sát pill dịch |
| `edges` | Nhóm trái sát mép trái, nhóm phải sát mép phải, pill ở giữa | Hai nhóm đứng yên |

Bên trái hay phải suy ra từ vị trí so với `Pill` trong `order`, không cần dữ liệu mới. `align` chỉ có tác dụng khi `balance = "row"`.

Hai chỗ cần sửa kỹ:

- `grow()` hiện **bỏ** đảo vượt lề. Khi căn trái, mở panel ở đảo bên phải của hàng có thể làm đảo đầu hàng biến mất. Cần dịch cả hàng trước, chỉ bỏ đảo khi tổng bề rộng vượt màn hình.
- `fit_apps` hiện tính một khoảng trống chung. Ở chế độ `pill` và `edges`, mỗi bên có hạn mức riêng: nửa màn hình trừ nửa pill và lề.

Nút Show desktop vẫn ở góc; khi căn phải, nó nhập vào cuối hàng. README đang hứa thanh “luôn ở giữa”, nên cần sửa README và `DESIGN.md`.

### Thu gọn

Làm theo ba mức, rủi ro tăng dần:

1. **Thu từng đảo** (`collapsed`): Memory, CPU, Disk còn vòng đo; Network còn một biểu tượng; chi tiết hiện ở tooltip.
2. **Mật độ gọn**: giảm khoảng đệm ngang và bỏ chữ phụ. Chiều cao giữ nguyên, nên không đụng vùng dành chỗ (app bar).
3. **Giảm chiều cao** (để sau): thay hằng `H`, `PILL_H`, `SLOT` bằng một struct `Metrics`. Các hằng này và `STRIP` xuất hiện ở 4 tệp: `layout.rs`, `overlay.rs`, `bar.rs`, `win.rs`.

Mức 3 khác cỡ Small: Small thu nhỏ cả chữ và panel, còn mức này chỉ làm thanh mỏng đi.

Khi thanh chật, đảo bị loại hiện được gỡ âm thầm. Thêm nút `⋯` để mở lại chúng, vẽ ngoài `order`.

### Tiêu chí nghiệm thu

- Mặc định cho ra đúng tọa độ như 0.6.0.
- Ở `pill`, tâm pill lệch tâm màn hình không quá 1 đơn vị khi đổi nhạc hay thông báo.
- Không đảo nào chồng nhau hay ra ngoài màn hình ở 1366×768, 1920×1080, 2560×1440, 1080×1920, cả mép trên và dưới.
- Kéo thả đảo vẫn đúng thứ tự ở mọi chế độ căn.

## Thư mục và biểu tượng

Thư mục nên là một lớp nhóm đặt **trên** danh sách ghim, không thay danh sách đó. `bar.pins` vẫn là danh sách phẳng, nên khi quay về 0.6.0 chỉ mất việc gom nhóm, không mất app.

```toml
# folders.toml
version = 1

[[folder]]
id = "f1"
name = "Lập trình"
apps = ["<app-id-1>", "<app-id-2>"]
places = ["bar"]      # bar, start
```

### Thư mục ứng dụng

- `core/tasks.rs` thêm hàm `group(tasks, folders) -> Vec<Slot>`, chạy sau `arrange()`; `Slot` là `App` hoặc `Folder`.
- Nút thư mục vẽ lưới 2×2 icon. Chấm chạy gộp mọi cửa sổ, chuyển hổ phách nếu một app cần chú ý.
- Bấm mở lưới app, dùng lại kiểu panel More apps. Có điều hướng bàn phím và tên cho trình đọc màn hình.
- Bản đầu tạo và sửa qua menu chuột phải (Thêm vào thư mục, Đổi tên, Rã nhóm). Bản sau mới thêm kéo app đè lên app, giữ 400 ms để phân biệt với đổi chỗ.
- `Win`+`1`…`9` đếm theo ô nhìn thấy; trúng thư mục thì mở thư mục.
- Alt+Tab không đổi.

Ghim thư mục trên đĩa (Downloads, dự án) không nằm trong đợt này.

### Biểu tượng

| Việc | Cách làm | Ưu tiên |
| --- | --- | --- |
| Sao lưu ảnh đã chọn | Chép vào `%LOCALAPPDATA%\Smooth\icons\`; `bar.icons` trỏ tới bản sao | Cao |
| Biến thể sáng/tối | Thêm bảng `bar.icons_light`; thiếu thì dùng ảnh chung | Vừa |
| Gói icon | Thư mục có `pack.toml` ánh xạ tên exe hoặc app id sang tệp | Vừa |
| Icon cho thư mục | Ảnh riêng hoặc lưới tự sinh | Vừa |
| Chọn icon trong `.exe`, `.dll` | Trích theo chỉ số | Thấp |

Thứ tự ưu tiên khi vẽ: ảnh người dùng chọn → gói icon → icon gốc. Đường dẫn trong `pack.toml` phải nằm trong thư mục gói (từ chối `..` và đường dẫn tuyệt đối).

Hiện `bar.icons` giữ đường dẫn tệp gốc, nên chuyển hay xóa ảnh là mất icon. Cache icon cần được xóa đúng khóa khi đổi gói hoặc đổi chế độ sáng tối.

## Preset và quy tắc ngữ cảnh

Preset là một bộ diện mạo và bố cục có tên; quy tắc quyết định khi nào dùng preset nào. Nên phát hành preset trước, vì quy tắc dựa hoàn toàn vào nó.

### Preset

| Preset được chứa | Preset không bao giờ chứa |
| --- | --- |
| Theme, tint, accent, glass, kiểu chuyển động | Ghim app, thư mục |
| `align`, `balance`, `density`, `order`, `collapsed` | Phím tắt, thay thế taskbar |
| Cỡ, mép, cỡ icon, phóng to, cách ẩn, dành chỗ | Tài khoản, lịch, nguồn AI, quyền riêng tư |

- Mỗi preset là một tệp TOML; trường nào vắng thì giữ giá trị của `base`.
- Có sẵn: Mặc định, Tập trung, Laptop gọn, Màn rộng, Trình chiếu.
- Thao tác: lưu từ cấu hình hiện tại, áp dụng, đổi tên, xóa, xuất, nhập.
- Trước khi áp dụng thủ công, giữ bản cũ để có nút **Hoàn tác**.
- Tệp nhập vào đi qua cùng bước `repair()` như `config.toml`.

### Quy tắc ngữ cảnh

```toml
# rules.toml
version = 1

[[rule]]
name = "Dùng pin"
when = { power = "battery" }
use = "laptop-gon"
```

Quy tắc xét từ trên xuống, quy tắc đầu tiên khớp sẽ thắng. Nhiều điều kiện trong một `when` phải cùng đúng. Bộ máy đặt ở `core/rules.rs`, nhận một ảnh chụp ngữ cảnh và trả về tên preset.

| Điều kiện | Tín hiệu kích hoạt |
| --- | --- |
| App đang ở trước, toàn màn hình | Sự kiện cửa sổ sẵn có (`look_around`) |
| Số màn hình, bề rộng, xoay dọc | `WM_DISPLAYCHANGE` |
| Cắm sạc, dùng pin | Sự kiện nguồn |
| Khung giờ | Một timer hẹn đúng mốc kế tiếp |
| Đang tập trung (focus timer) | Trạng thái timer |

Không có điều kiện theo desktop ảo: `DESIGN.md` ghi Windows không có API công khai phù hợp.

### Giữ cho quy tắc không gây khó chịu

- Chờ 500 ms ổn định rồi mới đổi; không đổi khi đang kéo thả hoặc mở panel.
- Quy tắc theo app chỉ được đổi màu, căn lề, mật độ và đảo. Đổi mép, cỡ hay dành chỗ sẽ dựng lại thanh và làm cửa sổ phóng to co giãn.
- Chế độ nhường game được ưu tiên hơn mọi quy tắc.
- Cài đặt hiện dòng “Đang do quy tắc … điều khiển” kèm nút tạm dừng.
- Khi người dùng sửa một trường đang bị quy tắc ghi đè, thay đổi được lưu vào preset đó. Các trường khác lưu vào `base`.

## Giao diện sáng tối

Nền tảng sáng tối đã có (`Theme::Dark`, `Light`, `Auto` và `Palette::new`), nên 0.6.1 chỉ cần mở rộng tùy chỉnh và sửa độ tương phản.

| Hạng mục | Cách làm | Ưu tiên |
| --- | --- | --- |
| Tương phản chữ phụ | Tăng alpha của `faint`, thêm test | Cao |
| High Contrast của Windows | Đọc `SPI_GETHIGHCONTRAST`, dùng màu hệ thống, tắt kính mờ (mã hiện chưa đọc cờ này) | Vừa |
| Nguồn của `Auto` | Chọn theo chế độ Windows (hiện tại) hoặc chế độ ứng dụng (`AppsUseLightTheme`) | Vừa |
| Tùy chỉnh theo chế độ | `[look.light]`, `[look.dark]` ghi đè `tint`, `accent`, `glass` | Vừa |
| Lịch chuyển | Giờ cố định, hoặc mọc/lặn tính từ `weather.town`; dùng timer một lần | Thấp |
| Chuyển màu mượt | Mờ chéo ngắn; tắt khi Windows tắt hoạt ảnh | Thấp |

`faint` được dùng cho dòng phụ cỡ 12 trong Cài đặt. Đo trên nền đặc `solid`, qua 24 sắc accent:

| Chế độ | `dim` | `faint` |
| --- | --- | --- |
| Tối | 8,2–8,4 : 1 | **4,1 : 1** |
| Sáng | 6,0 : 1 | **3,2 : 1** |

Cả hai giá trị `faint` thấp hơn mức 4,5 : 1 của WCAG AA cho chữ thường. Test hiện tại chỉ kiểm `text` và `on_accent`. Nên bổ sung `dim`, `faint` và trường hợp kính trên hình nền trắng và đen.

Preset và quy tắc đổi theme qua cùng đường `look()` và `restyle()` hiện có, không tạo đường vẽ thứ hai.

## Lộ trình, kiểm thử, rủi ro

Làm lần lượt từ P0 đến P5; mỗi giai đoạn chỉ qua khi đạt cổng của nó.

Cổng của từng giai đoạn:

- **P0 · Nền tảng:** lùi về 0.6.0 không mất cấu hình.
- **P1 · Bố cục:** mặc định trùng tọa độ 0.6.0.
- **P2 · Thư mục và biểu tượng:** xóa ảnh gốc không mất icon.
- **P3 · Preset:** xuất, nhập, hoàn tác đúng.
- **P4 · Quy tắc ngữ cảnh:** CPU lúc rảnh không tăng.
- **P5 · Phát hành 0.6.1:** CI xanh, đủ catalog tiếng Anh và tiếng Việt.
- **Giao diện sáng tối:** nhánh song song, bắt đầu sau P0.

P0 · Nền tảng · Cổng: lùi về 0.6.0 không mất cấu hình\
P1 · Bố cục · Cổng: mặc định trùng tọa độ 0.6.0\
P2 · Thư mục và biểu tượng · Cổng: xóa ảnh gốc không mất icon\
P3 · Preset · Cổng: xuất, nhập, hoàn tác đúng\
P4 · Quy tắc ngữ cảnh · Cổng: CPU lúc rảnh không tăng\
P5 · Phát hành 0.6.1 · Cổng: CI xanh, đủ catalog tiếng Anh và tiếng Việt\
Giao diện sáng tối · chạy song song

| Giai đoạn | Việc chính | Tệp chạm tới | Cỡ |
| --- | --- | --- | --- |
| P0 | Sao lưu cấu hình, tách `base`/`st.cfg`, sửa `faint` | `config.rs`, `app.rs`, `color.rs` | M |
| P1 | `align`, `balance`, thu đảo, mật độ gọn, nút `⋯` | hai `layout.rs`, `bar.rs`, `input.rs`, `settings.rs` | L |
| P2 | Nhóm app, sao lưu icon, gói icon | `tasks.rs`, `bar.rs`, `menu.rs`, `icons.rs`, `jobs.rs` | L |
| P3 | Tệp preset, áp dụng, hoàn tác, trang Cài đặt | `presets.rs` (mới), `settings.rs` | M |
| P4 | Bộ máy quy tắc và tín hiệu | `rules.rs` (mới), `app.rs` | M |
| Song song | High Contrast, tùy chỉnh theo chế độ, lịch | `color.rs`, `util.rs`, `app.rs` | M |

Cỡ là độ lớn tương đối (M vừa, L lớn), không phải ước lượng thời gian.

### Kiểm thử

- **Đơn vị (`core`, `shapes`)**: xếp đảo theo mọi chế độ; `group()`; `resolve()`; thứ tự quy tắc; tương phản; đọc tệp hỏng.
- **Hình ảnh**: `smooth --render` cho sáng, tối, thêm `vi`.
- **Thủ công**: hai màn hình khác tỉ lệ, rút và cắm màn hình, game toàn màn hình, `taskkill /F` khi đang ẩn taskbar.
- **Trước khi gửi**: `cargo fmt`, `clippy`, `test` như `CONTRIBUTING.md`.

### Rủi ro

| Rủi ro | Giảm thiểu |
| --- | --- |
| Lùi bản làm mất thiết lập mới | Tệp riêng, bản sao `config.v06.toml`, thử lùi bản ở P0 |
| Quy tắc khiến thanh nhảy liên tục | Chờ 500 ms, giới hạn trường theo app, nút tạm dừng |
| Kéo thả lỗi khi thêm căn lề và thư mục | Giữ logic vị trí trong `core` và viết test trước |
| Trang Cài đặt quá tải | Thêm trang Bố cục và trang Preset riêng |
| Chuỗi mới thiếu bản dịch | Mỗi chuỗi qua `tr()` và có đủ trong 15 tệp `lang` (tiếng Anh là khóa) |

### Đã chốt

- Số phiên bản: 0.6.1.
- Ghim thư mục trên đĩa: không làm trong đợt này.
- Sửa tay khi quy tắc đang chạy: lưu vào preset đang được quy tắc dùng.
