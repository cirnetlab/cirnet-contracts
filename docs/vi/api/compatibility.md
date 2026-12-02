# Các mốc tương thích được hỗ trợ

[English](../../en/api/compatibility.md) · Tiếng Việt

[Mục lục tài liệu](../index.md)

## Định danh phát hành và OpenAPI

Hệ thống 0.1.4 đã chọn wheel và SDK 0.1.2 được công bố trong thế hệ kho gốc. Kho này tạo crate Rust và SDK 0.3.0-dev.1. Remote ghi mã nguồn ứng viên, tên tệp, kích thước và SHA-256 cho mỗi artifact được chọn.

| Trường hoặc miền | Ý nghĩa |
| --- | --- |
| `openapi: 3.1.0` | Đặc tả dùng để đọc bản bàn giao. |
| `info.version: 0.1.2` đã chốt | Phiên bản tài liệu bàn giao FastAPI. SHA-256 là `dc39c874386eba2b58f8b5c631cbee0d63ded86cf287aea63f54e4a237ff8f08`. |
| `info.version: 0.2.4` của native | Phiên bản tài liệu do ứng viên Remote 0.2.4 xuất từ bản bàn giao đã chốt. Bản xuất có mã băm và tập thao tác hỗ trợ riêng. |
| `/api/v2` và `operationId` | Đường dẫn chọn biến thể định dạng truyền. ID phân biệt hoa thường, định danh thao tác và binding được sinh. |
| DTO, schema và định dạng truyền | CircuitGraph, bài tập, RPC 2.0, NCAP và bao lệnh FPGA có phiên bản độc lập. |

Hai trường phiên bản OpenAPI có định nghĩa riêng theo [đặc tả OpenAPI 3.1.0](https://spec.openapis.org/oas/v3.1.0.html#info-object). Remote sở hữu các thao tác được xuất. Giữ byte và dấu vân tay đã chốt, gồm siêu dữ liệu. Đối chiếu SDK ứng viên với đúng bản xuất native, rồi ghi SHA-256 của cả bản xuất gốc và SDK đã đóng gói. Dấu vân tay OpenAPI do trình sinh ghi mô tả bản chiếu đã chuẩn hóa. SDK ứng viên sinh từ bản bàn giao FastAPI có phạm vi tương thích khác.

Dùng [SemVer](https://semver.org/) cho crate và SDK npm, cùng quy tắc phiên bản gói Python cho wheel. Trong giai đoạn 0.x, mỗi profile được hỗ trợ giữ ID thao tác đã công bố và phạm vi tương thích đã khai báo cho tới quyết định ngừng hỗ trợ tường minh. Phân loại thay đổi binding hoặc ID là tương thích mã nguồn, thay đổi đường dẫn, DTO, MIME hoặc giao thức là tương thích định dạng truyền, và thay đổi quyền, lỗi hoặc tác dụng là tương thích hành vi. Ghi yêu cầu hoặc quyết định, bên sản xuất và tiêu thụ bị ảnh hưởng, hướng dẫn chuyển đổi, định danh artifact và ca kiểm thử cho phạm vi hỗ trợ. Hậu tố thao tác như `V2` không quy định phiên bản gói.

Khi chuyển đổi, máy khách dùng binding thao tác của profile đã chọn. Nếu chưa rõ kết quả lệnh ghi, đối chiếu trạng thái qua thao tác đọc đã công bố trước khi chủ động gửi lại.

## Ứng viên API Virtual Digital

Profile bổ sung Virtual Digital khai báo sáu thao tác `/api/v3` để xác thực CircuitGraph 1.3, quản lý bản ghi mạch và tạo thí nghiệm. DTO tài liệu dùng profile `3.0`. Thao tác tạo thí nghiệm chọn tài liệu Remote thuộc quyền sở hữu và revision bất biến của tài liệu đó. Đồ thị mang theo nguồn gốc bản chiếu native. Run, Stop, kết quả, truyền capture và Hardware RPC dùng các hợp đồng hiện hành.

Profile mở rộng bản bàn giao bên cạnh Foundation `1.0.0-candidate.2`. Chọn fragment OpenAPI đã xác minh với bản build Remote tương thích rồi sinh SDK từ đúng bản xuất của máy chủ. [Schema của profile](../../../contracts/api/virtual-digital.schema.json) · [Fragment OpenAPI](../../../contracts/api/virtual-digital.openapi.json)

Bản chiếu browser được sinh chứa DTO và validator của profile. Binding cho `/api/v3` lấy từ bản xuất Remote tương thích. Sau khi thay đổi schema hoặc manifest, sinh lại bản chiếu và dấu vân tay trong phiên artifact ngoài kho. [Kiểm tra SDK](../native.md#sinh-và-kiểm-chứng-sdk)

## Kiểm chứng và hồ sơ lịch sử

Trình sinh Rust kiểm tra tính duy nhất của ID trên toàn bộ thao tác HTTP trực tiếp trước khi chọn các tuyến SDK. Trình sinh nhận diện DTO của thao tác qua `x-cirnet-contract` và từ chối các cấu trúc chưa hỗ trợ như webhook, callback và path item qua tham chiếu. Chạy các kiểm tra SDK, NCAP và RPC hiện hành theo [hướng dẫn kiểm chứng](../verification.md).

[Hồ sơ trước W1 và sau W7](../../history/compatibility/pre-w1-post-w7/README.md) giữ bản chụp mã nguồn trước W1 và định dạng truyền công khai sau W7 trong lịch sử kho. Đây là các mốc chưa phát hành. [Fixture RPC](../../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto) giữ nguyên byte protobuf để đối chiếu descriptor. Gói chạy native chứa hợp đồng RPC chuẩn.

## Chuyển đổi tên

Tên máy chủ schema và gói RPC v2 hiện tại dùng tên CIRNET chuẩn. Gói native xuất descriptor chuẩn. Registry ngoại tuyến phân giải các bí danh URI schema được hỗ trợ. [Ghi chú gốc](../../history/compatibility/pre-w1-post-w7/original-notes.md) lưu cách đối chiếu tên và các bí danh dịch vụ kiểm tra trạng thái.

Bản bàn giao đã chốt đối chiếu `cirnet_session` và `X-CIRNET-CSRF` như bí danh chính xác của `netcircuit_session` và `X-CSRF-Token`. Bản chụp ghi loại, vị trí và yêu cầu thông tin xác thực cùng hai kiểu media bản ghi đo. Profile Python đã kiểm thử cả hai tên cookie, header và Accept. Ứng viên native dùng thông tin xác thực và MIME bản ghi đo chuẩn. [Truyền tải theo profile](ncap.md#truyền-tải-http-theo-profile)

CircuitGraph 1.3 là profile trao đổi đồ thị hiện hành. [Hướng dẫn khôi phục CircuitGraph](circuit-graph.md#khôi-phục-ngoại-tuyến) dẫn đến ứng viên đã lưu cho bản 1.0–1.2.
