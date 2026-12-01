# Hợp đồng Circuit Graph

[English](../../en/api/circuit-graph.md) · Tiếng Việt

[Mục lục tài liệu](../index.md)

## Trao đổi CircuitGraph 1.3

Dùng `CircuitGraphV13` cho luồng trao đổi mạch độc lập mới. Schema có ID
`https://cirnet.local/contracts/circuit/1.3/schema.json`. Rust cung cấp
`circuit_graph::CircuitGraphV13`. SDK cung cấp DTO và bộ kiểm tra sinh tự động
từ `@cirnet/contracts/dto` và `@cirnet/contracts/validators.structural`.
Schema quy định cấu trúc truyền. Bộ kiểm tra Rust và SDK còn xác thực
tham chiếu, ID, phân cấp, độ rộng và độ sâu bộ nhớ, cùng liên kết vật lý.
Các profile API, bài tập, mô phỏng và phần cứng giữ tham chiếu hiện hành.
[Schema CircuitGraph 1.3](../../../contracts/circuit/circuit-v1.3.schema.json)

Ngày 2026-12-01, chủ dự án phê duyệt ngừng dùng CircuitGraph 1.0–1.2 trong
sản phẩm đang phát triển sau khi các luồng thay thế bảo toàn chức năng và
qua kiểm thử. CircuitGraph 1.3 là định dạng trao đổi đích. Giữ các định dạng
trước trong Foundation đã kiểm định, lịch sử Git và luồng chuyển đổi ngoại
tuyến được phê duyệt. Các luồng đang chuyển đổi vẫn giữ hỗ trợ hiện tại.

Bên gọi cấp định danh mạch. Nguồn gốc native chứa ID dự án, ID sơ đồ,
ID cụm lắp ráp nếu có, digest manifest nguồn và digest tài nguyên đã chọn.
Mạng logic nối cổng và điểm đã khai báo. Một đầu cuối chỉ thuộc tối đa một
mạng. Cạnh cũ giữ hướng và metadata riêng trong mạng. Không suy ra đầu phát
từ cổng thụ động hoặc hình học. Phân cấp trang, điểm nối, bus và linh kiện
nhiều đơn vị giữ định danh đã ghi.

`position_nm` dùng chuỗi thập phân có dấu biểu diễn số nguyên 64 bit. Tham số
điện lưu cách viết số JSON chính xác. Từ bộ nhớ và điều khiển dùng chuỗi hex
chữ thường. Vị trí vật lý dùng milimét binary64 và quaternion tay phải XYZW.
Các trường `_json` chứa đối tượng JSON dạng văn bản để trình duyệt giữ được
giá trị ngoài độ chính xác số JavaScript. Trình đọc Rust và CLI giới hạn
16 MiB, 20.000 thực thể và 100.000 mạng. Schema ghi giới hạn từng mảng.

Trường tùy chọn `physical.links` biểu diễn dây có ít nhất một đầu nối
vào cổng linh kiện. Đầu kiểu cổng chỉ rõ instance cụm lắp ráp và cổng đã
khai báo của instance sơ đồ được tham chiếu. Đầu kiểu tiếp điểm chỉ rõ
instance board và lỗ tiếp xúc. Dây jumper giữa hai board giữ cấu trúc hiện
có. Danh sách tùy chọn `terminal_ports` ánh xạ định danh chân package sang
cổng logic theo biến thể linh kiện native đã chọn. Kết nối lắp trên board
cần ánh xạ chân tường minh. Bộ chiếu đọc dây từ thuộc tính cụm lắp ráp
`cirnet.physical-links.v1`.
Bên sở hữu xác thực dây dựa trên tập tài nguyên nhất quán trước khi sử dụng.
Bộ ghi trường này cần bộ đọc hỗ trợ phần mở rộng. Bộ đọc nghiêm ngặt cũ
từ chối trường bổ sung.

### Di trú phiên bản cũ

Truyền JSON gốc vào standard input của lệnh native.

~~~sh
cirnet-contracts migrate-circuit CONTRACTS_ROOT < legacy.json > exchange.json
cirnet-contracts validate CONTRACTS_ROOT CircuitGraphV13 structural < exchange.json
~~~

Trình di trú xác thực profile nguồn 1.0, 1.1 hoặc 1.2 rồi nhóm cạnh thành
mạng. CLI xuất đồ thị ra standard output và báo trạng thái có cấu trúc qua
standard error. Kết quả Rust mượn byte nguồn đồng thời ghi SHA-256 của chúng.
Các trạng thái gồm chuyển đổi đầy đủ, cần ngữ cảnh hoặc chỉ bảo toàn dữ
liệu. Nguồn sai, phiên bản ngoài phạm vi và định danh hoặc đầu cuối mơ hồ
trả lỗi có kiểu. Giữ tệp nguồn khi cần đối chiếu nguyên byte.

Cung cấp `LegacyContext` để chọn đúng revision danh mục, bí danh, mặc định
lịch sử, ưu tiên tham số và điều khiển lưu bền. Giá trị chưa hiểu và null
tường minh được giữ trong thuộc tính dạng văn bản. Độ rộng và hướng cổng
cần khai báo danh mục. Chỉ áp dụng 2,54 mm trên 0,13 đơn vị khi bên gọi chọn
quy ước bảng mạch lịch sử. Hệ tay phải ánh xạ `[x,y,z]` sang `[x,-z,y]`.
Góc Euler thân lắp linh hoạt ghép theo YXZ. Cần tiếp điểm và revision chính
xác của linh kiện, vỏ và profile để ánh xạ lắp đặt. Hình học chưa giải được
giữ dữ liệu gốc và có chẩn đoán. `legacy_native_id` mã hóa hex UTF-8 có thể
đảo ngược với ID tối đa 62 byte. ID dài hơn cần liên kết tường minh và đơn ánh.

### Liên thông dự án

Dùng crate nội bộ `cirnet-contracts-format-projection` để truy cập API
portable của Format Core 0.2.0. Truyền manifest nhất quán, revision nội dung chính xác, byte tài liệu
và token revision tài nguyên. Project Manager cung cấp dữ liệu này qua
`read_projection_context`. Adapter đối chiếu byte với token và kiểm tra
tham chiếu kỹ thuật theo Format Core. Nhóm tiếp điểm và dây uốn được giữ
theo thiết kế. Ràng buộc, khớp và vị trí theo cấu hình vẫn ở tài liệu lắp ráp
native đã ghim và có chẩn đoán khi xuất hiện.

`plan_schematic_import` nhận bố cục sơ đồ do bên gọi cung cấp. API chuyển
mạng, bộ nhớ và giá trị lưu bền được hỗ trợ, đối chiếu revision linh kiện
với nguồn native và yêu cầu liên kết thực thể cho nguồn cũ. Kết quả là byte
được Format xác thực cùng nguồn trao đổi. Áp dụng qua giao dịch của dự án
để kiểm tra revision và cập nhật cụm lắp ráp phụ thuộc. Sửa vị trí, mô hình
vật lý và phần mở rộng cần thao tác từ bên sở hữu chuyên ngành.
[Consumer kiểm chứng độc lập](../../../tests/foundation_consumer/tests/integration.rs)

Interface có thể dùng DTO để xem trước dữ liệu nhập và hiển thị xung đột
revision. Remote quản lý định tuyến theo phiên bản và công bố. Simulator
và Hardware dùng profile hỗ trợ, quyết định thực thi và phân quyền riêng
của bên sở hữu. Dữ liệu đo, dây đã quan sát và kích thích lúc chạy nằm ngoài
trao đổi thiết kế đã soạn.

## Phiên bản cũ

[CircuitGraph](../../../contracts/circuit/legacy/circuit.schema.json) biểu diễn ý định logic ở cấp ứng dụng. Cấu trúc 1.0 yêu cầu `schema_version`, `circuit_id`, `modules` và `connections`. Đây là ví dụ tối thiểu về cấu trúc.

~~~json
{"schema_version":"1.0","circuit_id":"empty","modules":[],"connections":[]}
~~~

Không đưa địa chỉ thanh ghi FPGA, đường dẫn SPI Linux hoặc địa chỉ ma trận chuyển mạch thô vào đồ thị. Hardware Service phụ trách chuyển đổi sang thao tác phần cứng. Thay đổi phá vỡ tương thích cần phiên bản schema mới và cập nhật bên tiêu thụ.

Cùng schema đọc được lắp đặt vật lý cứng 1.1 qua [schema mô-đun](../../../contracts/circuit/legacy/module.schema.json). [Schema 1.2](../../../contracts/circuit/legacy/circuit-v1.2.schema.json) bổ sung cụm lắp linh hoạt và bộ mô tả vật lý tự do được ghim. `AnySupportedCircuitGraph` chọn cấu trúc cũ hoặc 1.2 được hỗ trợ. Trình đọc 1.0 và 1.1 cũ giữ ranh giới phiên bản đã chốt. Xem [bố trí linh kiện](https://github.com/cirnetlab/cirnet-remote/blob/master/docs/vi/architecture/component-placement.md) và [lắp đặt linh hoạt](../../../contracts/design/flexible-placement.md) để biết hành vi lưu trữ và API.

## Trường trình biên tập cũ

Mô-đun có thể chứa `position: {x,y,z}` trong hệ tọa độ thế giới Three, với Y là độ cao và XZ là mặt làm việc. `rotation` không bắt buộc, tính theo độ quanh trục Y của thế giới. Các trường trình bày này không đổi ý nghĩa điện. Schema mô-đun có thể mở rộng vốn đã cho phép xoay. Trường này được định nghĩa rõ kiểu số mà không đổi phiên bản đồ thị 1.0.

Một [kết nối](../../../contracts/circuit/legacy/connection.schema.json) có các điểm cuối được đặt tên.

~~~json
{"source":"moduleID.portID","destination":"moduleID.portID"}
~~~

Lệnh biên tập dùng cổng từ [danh mục thiết bị](../../../contracts/catalog/editor/components.json). Lệnh từ chối hướng hoặc độ rộng không tương thích, cạnh trùng và bộ điều khiển đầu vào bổ sung. Cho phép một đầu ra nối nhiều đầu vào. Đầu cuối thụ động dùng `inout`. Backend và bộ mô phỏng phân tích mạng điện. Xóa mô-đun xóa các cạnh nối với nó, còn di chuyển hoặc xoay giữ nguyên ID điểm cuối.

Nhập cục bộ từ chối ID mô-đun trùng, tham chiếu tới mô-đun không tồn tại, hình học không hữu hạn và ảnh bộ nhớ cục bộ sai. Kiểu linh kiện và tên cổng chưa nhận diện vẫn được giữ khi nhập. Hình biểu diễn dự phòng và Inspector hiển thị chúng mà không tự tạo ánh xạ. Schema hoặc API chấp nhận cấu trúc chưa xác nhận tính đúng điện hoặc khả năng thực thi. Xem [tài liệu đồ thị gốc](../../../contracts/circuit/README.md) và [ví dụ lắp cứng](../../../tests/fixtures/circuit/physical-hc08-led.json).
