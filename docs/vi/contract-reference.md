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
| CircuitGraph | CircuitGraph 1.3 là hợp đồng trao đổi chuẩn. Các bên tiêu thụ hiện tại vẫn dùng 1.0–1.2. Hình học hiển thị không tạo kết nối điện. Xem [CircuitGraph](api/circuit-graph.md) và [lắp linh hoạt](../../contracts/design-models/flexible-placement.md). |
| Bài tập và phòng thí nghiệm vật lý | Assignment 1.0 vẫn dùng được song song với AssignmentDefinitionV2 2.0. Physical Lab 1.0 có phiên bản riêng. Xem [bài tập](assignment.md) và [Physical Lab](api/physical-lab.md). |
| API công khai và thời gian thực | Remote phụ trách đăng ký thao tác. Bản bàn giao FastAPI đã chốt lưu API Python. Ứng viên native xuất các thao tác được hỗ trợ để dựng SDK riêng. Xem [định danh phát hành và OpenAPI](api/compatibility.md#định-danh-phát-hành-và-openapi). |
| Bản ghi đo | [Định dạng NCAP](api/ncap.md) mô tả sự kiện số v1 và định dạng lấy mẫu v2. Kiểm tra bố cục và giới hạn độc lập với phiên bản ứng dụng. |
| Trình biên tập và bộ nhớ | Xem [bộ mô tả và thuộc tính trình biên tập](../../contracts/design-models/README.md), [biên soạn danh mục](catalog.md) và [ảnh bộ nhớ](memory.md). |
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
| [`contracts/`](../../contracts/README.md) | Schema và giao thức tại các đường dẫn đã đăng ký. `circuit-schema/` nhóm schema trao đổi chuẩn và schema đồ thị cũ còn hỗ trợ. `design/` quản lý cấu trúc trình bày của dây. `design-models/` chứa schema lắp đặt, hình học, tín hiệu và dữ liệu tô pô, cơ khí được khai báo. |
| [`device-library/`](../../device-library/README.md) | Định nghĩa thiết bị có thể chỉnh sửa. Rust sinh danh mục linh kiện vật lý và cổng tín hiệu vào các đường dẫn runtime trong `contracts/design-models/`. |
| `contracts/browser/` và [`packages/public-sdk/`](../../packages/public-sdk/README.md) | Bản chiếu lưu trong kho hỗ trợ khởi tạo cục bộ và đối chứng. Gói npm dựng cùng cấu trúc tiêu thụ từ đầu ra đã sinh. `artifacts.json` ghi ánh xạ sao chép trước đây. |
| `adapters/format-projection/` | Cầu nối tùy chọn từ Format Core portable sang hợp đồng trao đổi chuẩn. Contracts Core build và đóng gói độc lập. |
| `tools/codegen/`, `tools/packaging/`, `tools/verification/` | Bộ sinh Node và kiểm tra đồ thị, đóng gói native và định danh nguồn, kiểm chứng native và SDK. `scripts/` giữ các điểm vào đang được repo khác sử dụng. [Lệnh build](native.md) |
| [`tools/artifact-paths/`](../../tools/artifact-paths/README.md) | Gói cấp phát đầu ra ngoài kho và cầu nối Python được phân phối riêng. |
| [`tests/fixtures/`](../../tests/fixtures/README.md) và `contracts/fixtures/` | Dữ liệu kiểm tra tuân thủ và mốc đối chứng. `tests/fixtures/design/` cấp dữ liệu cho các fixture đối chứng thiết kế trong cấu trúc SDK hiện có. `contracts/design-models/fixtures/` giữ các đầu vào đang được tham chiếu theo đường dẫn tài nguyên. |
| [`contracts/compatibility/`](../../contracts/compatibility/README.md) và [`contracts/catalog-source/`](../../contracts/catalog-source/README.md) | Bằng chứng định dạng truyền và danh mục trước đây. Gói native giữ bản sao danh mục để tương thích. Bộ sinh hiện tại đọc `device-library/`. |

Đường dẫn tài nguyên là một phần của gói native. Giữ đường dẫn schema
đã đăng ký, danh mục runtime thiết kế và ví dụ CircuitGraph mà Interface
đọc trực tiếp. Bộ sinh ghi bản chiếu ra cây bên ngoài với bản bàn giao
OpenAPI được chọn. Dấu vân tay lưu trong kho mô tả bản chiếu đó. Di chuyển
đầu vào được băm làm đổi dấu vân tay nguồn. Dấu vân tay schema công khai và
OpenAPI phản ánh nội dung sinh ra.
[Định danh phát hành và OpenAPI](api/compatibility.md#định-danh-phát-hành-và-openapi)

## Vòng đời hợp đồng

| Hợp đồng | Trạng thái và cách dùng |
| --- | --- |
| CircuitGraph 1.3 | CURRENT cho trao đổi độc lập |
| CircuitGraph 1.0, 1.1 và 1.2 | SUPPORTED cho bên tiêu thụ hiện tại và di trú tường minh. Hai bản đầu dùng chung schema, còn union hiện có nhận 1.0–1.2. |
| Hardware RPC 2.0 | CURRENT |
| Hardware RPC v1 | LEGACY, giữ để tương thích lịch sử |
| Assignment 1.0 và 2.0, Flexible Mount 1.0 và 1.1 | SUPPORTED theo profile tương ứng |
| Memory Image 1.0, Physical Lab 1.0 và Public Placement API 2.0 | SUPPORTED, có phiên bản độc lập |

## Đường dẫn triển khai đã chuyển

| Đường dẫn trước đây | Đường dẫn hiện tại |
| --- | --- |
| `src/circuit_graph/{legacy,semantics}.rs` | `src/circuit_graph/{migration,validation}.rs` |
| `src/generator.rs`, `src/generator/catalog/lint.rs` | `src/generator/mod.rs`, `src/generator/catalog_lint.rs` |
| `src/validation/design/geometry.rs`, `src/capture.rs` | `src/validation/geometry.rs`, `src/capture/mod.rs` |
| `contracts/codegen/*.mjs` | `tools/codegen/*.mjs` |
| `scripts/{package-native,source-identity}.mjs` | `tools/packaging/{package-native,source-identity}.mjs` |
| `scripts/check-native-package.mjs`, `scripts/check_public_sdk.mjs`, `scripts/test-native-parity.ps1` | `tools/verification/check-native-package.mjs`, `tools/verification/check-public-sdk.mjs`, `tools/verification/test-native-parity.ps1` |
| `contracts/design-models/fixtures/{rigid-leads,sealed-package}-parity.json` | `tests/fixtures/design/{rigid-leads,sealed-package}-parity.json` |
