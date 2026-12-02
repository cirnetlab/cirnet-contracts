# Bảng tra hợp đồng dữ liệu

[English](../en/contract-reference.md) · Tiếng Việt

[Mục lục tài liệu](index.md)

[Manifest tài nguyên](../../contracts/manifest.json) ghi định danh, phiên bản, quyền sở hữu và phạm vi truy cập. URI schema dùng `https://cirnet.local/`. Registry ngoại tuyến cũng phân giải URI cũ `https://netcircuit.local/` mà không tải schema qua mạng.

[Kiến trúc Ecosystem](https://github.com/cirnetlab/cirnet-rules/blob/master/docs/tai-lieu-kien-tuc-he-thong/cirnetlab-architecture-vi.md) phân công quyền sở hữu hợp đồng dùng chung. [Kiến trúc Lab-First](https://github.com/cirnetlab/cirnet-rules/blob/master/docs/tai-lieu-kien-tuc-he-thong/cirnet-architecture-lab-first-vi.md) quy định cách các dịch vụ Lab sử dụng các hợp đồng đó.

| Bên sở hữu | Ranh giới |
| --- | --- |
| Contracts | Schema chuẩn của CircuitGraph và các dữ liệu khác, đầu vào danh mục thiết bị, descriptor Hardware RPC và giao thức logic FPGA, định dạng NCAP, fixture kiểm tra tuân thủ, binding Rust và binding TypeScript sinh tự động. |
| Remote | Đăng ký tuyến, hành vi và phân quyền ứng dụng, bản xuất OpenAPI của từng profile API và lựa chọn bản phát hành hệ thống. Contracts dùng bản xuất đã được rà soát để sinh SDK. |
| Hardware và FPGA | Hardware sở hữu hành vi trạm cục bộ và lớp truyền tải nội bộ. FPGA sở hữu RTL bộ điều khiển và bằng chứng trên bo. Contracts sở hữu định dạng logic dùng chung tại các ranh giới đó. |

| Chủ đề | Ranh giới hiện tại và tài liệu |
| --- | --- |
| CircuitGraph | CircuitGraph 1.3 là hợp đồng trao đổi chuẩn. Hình học hiển thị không tạo kết nối điện. Xem [CircuitGraph](api/circuit-graph.md). |
| Bài tập và phòng thí nghiệm vật lý | AssignmentDefinitionV3 3.0 tham chiếu CircuitGraph 1.3. Physical Lab 1.0 có phiên bản riêng. Xem [bài tập](assignment.md) và [Physical Lab](api/physical-lab.md). |
| API công khai và thời gian thực | Remote phụ trách đăng ký thao tác. Bản bàn giao FastAPI đã chốt lưu API Python. Ứng viên native xuất các thao tác được hỗ trợ để dựng SDK riêng. Xem [định danh phát hành và OpenAPI](api/compatibility.md#định-danh-phát-hành-và-openapi). |
| Bản ghi đo | [Định dạng NCAP](api/ncap.md) mô tả sự kiện số v1 và định dạng lấy mẫu v2. Kiểm tra bố cục và giới hạn độc lập với phiên bản ứng dụng. |
| Trình biên tập và bộ nhớ | Xem [bộ mô tả và thuộc tính trình biên tập](../../contracts/design/README.md), [biên soạn danh mục](catalog.md) và [ảnh bộ nhớ](memory.md). |
| Hardware RPC | [RPC 2.0](hardware-rpc.md) dùng `cirnet.hardware.v2`. Profile Python đã phát hành hỗ trợ tên dịch vụ cũ. Profile native dùng dịch vụ chuẩn. |
| Bao lệnh FPGA | [Hướng dẫn điều khiển và giao thức](fpga-protocol.md) mô tả bao logic `1.0-scaffold` và bản đồ dự kiến `1.0-reserved`. Khung truyền tải và firmware vật lý cần bằng chứng phần cứng. |
| Tương thích | [Các mốc đã chốt](api/compatibility.md) bao quát định dạng truyền công khai, schema và cấu trúc NCAP được hỗ trợ. Dùng hợp đồng có phiên bản riêng cho thay đổi phá vỡ tương thích. |

Phiên bản CircuitGraph, Assignment, Lab, RPC, NCAP và FPGA độc lập với phiên bản bản phân phối. Kiểm tra schema hoặc giao tiếp không xác nhận an toàn điện hoặc khả dụng vật lý.

## Triển khai Rust

Crate `cirnet-contracts-native` phân giải ngoại tuyến cả hai host URI của schema từ thư mục nguồn được chỉ định. Bản build 0.3.0-dev.1 xuất descriptor Hardware RPC chuẩn. Module NCAP trả thời điểm frame lấy mẫu dưới dạng tử số thập phân chính xác và mẫu số nguyên. Chuỗi đầu vào dùng các giá trị vô hướng Unicode. [Hướng dẫn build, CLI và đối chứng](native.md)

## Đường dẫn trong kho

| Đường dẫn | Trách nhiệm |
| --- | --- |
| `src/` và `build.rs` | Mô hình hợp đồng Rust, xác thực, codec NCAP, bộ sinh, CLI và biên dịch Hardware RPC. `src/python_tests.rs` cung cấp cầu nối PyO3 dành cho kiểm thử. |
| [`contracts/`](../../contracts/README.md) | Schema và giao thức tại các đường dẫn đã đăng ký. `circuit/` chứa schema trao đổi chuẩn. `design/` chứa schema trình bày, lắp đặt, hình học và tín hiệu. `catalog/mechanics/` chứa dữ liệu tô pô và cơ khí được khai báo. |
| [`contracts/catalog/`](../../contracts/catalog/README.md) | Định nghĩa thiết bị có thể chỉnh sửa. Rust sinh danh mục linh kiện vật lý và cổng tín hiệu vào các đường dẫn runtime trong `contracts/design-models/`. |
| `contracts/browser/` và [`packages/public-sdk/`](../../packages/public-sdk/README.md) | Bản chiếu lưu trong kho hỗ trợ khởi tạo cục bộ và đối chứng. Gói npm dựng cùng cấu trúc tiêu thụ từ đầu ra đã sinh. `artifacts.json` ghi ánh xạ sao chép trước đây. |
| `packages/format-projection/` | Cầu nối tùy chọn từ Format Core portable sang hợp đồng trao đổi chuẩn. Contracts Core build và đóng gói độc lập. |
| `tools/codegen/` và `tools/` | Bộ sinh Node và kiểm tra đồ thị, đóng gói native và định danh nguồn, kiểm chứng native và SDK. `scripts/` giữ các điểm vào đang được repo khác sử dụng. [Lệnh build](native.md) |
| [`packages/artifact-paths/`](../../packages/artifact-paths/README.md) | Gói cấp phát đầu ra ngoài kho và cầu nối Python được phân phối riêng. |
| [`tests/fixtures/`](../../tests/fixtures/README.md) và `contracts/fixtures/` | Dữ liệu kiểm tra tuân thủ và mốc đối chứng. `tests/fixtures/design/` cấp dữ liệu cho các fixture đối chứng thiết kế trong cấu trúc SDK hiện có. `contracts/design-models/fixtures/` giữ các đầu vào đang được tham chiếu theo đường dẫn tài nguyên. |
| [Fixture đối chiếu RPC](../../tests/fixtures/rpc/legacy-v2/rpc_v2.proto) | Protobuf RPC v2 đã chốt để đối chiếu descriptor. Crate nguồn chứa đầu vào build này. |
| [Hồ sơ tương thích](../history/compatibility/2026-10-16/README.md) | Bản chụp schema và định dạng truyền lưu ngoài các gói sản phẩm. |
| [`contracts/catalog-source/`](../../contracts/catalog-source/README.md) | Gói native giữ bản sao danh mục để tương thích. Bộ sinh hiện tại đọc `contracts/catalog/`. |

Crate gốc cung cấp Contracts Core. Adapter Format Projection và hai gói npm
có manifest riêng trong `packages/`. Core hoạt động độc lập với Format Core và
Project Manager.

Bảng ánh xạ ghi các đường dẫn checkout và phân phối cũ. Chỉnh sửa nguồn
tại đường dẫn trong `contracts/manifest.json` rồi chạy
`node tools/resource-layout.mjs --sync` sau khi cập nhật tài nguyên có ánh xạ.
Trình kiểm tra đối chiếu từng byte. Cargo giữ các bản sao cần thiết cho bên
đọc trực tiếp archive. Gói tài nguyên Windows giữ danh sách đường dẫn đã
phát hành và nhận manifest được chiếu theo danh sách đó. SDK giữ cấu trúc
đầu ra cùng dấu vân tay schema và OpenAPI độc lập.
[Định danh phát hành và OpenAPI](api/compatibility.md#định-danh-phát-hành-và-openapi)

## Vòng đời hợp đồng

| Hợp đồng | Trạng thái và cách dùng |
| --- | --- |
| CircuitGraph 1.3 | CURRENT cho trao đổi độc lập |
| CircuitGraph 1.0–1.2 | Đã ngừng dùng trong sản phẩm native. Xem [khôi phục ngoại tuyến](api/circuit-graph.md#khôi-phục-ngoại-tuyến). |
| Hardware RPC 2.0 | CURRENT |
| Hardware RPC v1 | LEGACY, giữ để tương thích lịch sử |
| Assignment 3.0 | Hiện hành cho biên soạn và truy cập theo quyền. Các phiên bản trước nằm trong bản Foundation đã chốt. |
| Flexible Mount, Memory Image 1.0 và Physical Lab 1.0 | Có phiên bản độc lập. Xem manifest tài nguyên để biết các profile đã đăng ký. |

## Đường dẫn triển khai đã chuyển

| Đường dẫn trước đây | Nguồn hiện tại |
| --- | --- |
| `contracts/circuit-schema/` và `contracts/memory/` | `contracts/circuit/` và `contracts/circuit/memory-image.schema.json` |
| `contracts/design-models/` và `device-library/` | `contracts/design/` và `contracts/catalog/` |
| `contracts/physical-lab/`, `contracts/assignment/` và `contracts/public/` | `contracts/lab/` và `contracts/api/` |
| `contracts/hardware/v2/`, proto Hardware v1 và schema điều khiển FPGA | `contracts/hardware/rpc/{v2,legacy}/` và `contracts/hardware/fpga/` |
| `adapters/format-projection/` và `tools/artifact-paths/` | `packages/format-projection/` và `packages/artifact-paths/` |
| `tools/packaging/` và `tools/verification/` | `tools/` |
| Fixture mạch, bản ghi và nguồn đối chứng lịch sử | `tests/fixtures/{circuit,capture,legacy}/` |
