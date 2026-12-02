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

Các phiên bản CircuitGraph 1.0–1.2 đã ngừng dùng trong sản phẩm native.
Đường cơ sở Foundation đã kiểm định và lịch sử Git lưu các định dạng cũ
cùng quy trình chuyển đổi ngoại tuyến đã được xác minh.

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

### Khôi phục ngoại tuyến

CLI native hiện tại xác thực CircuitGraph 1.3. Để khôi phục Graph 1.0–1.2,
dùng candidate tương thích đã lưu, đúng các tệp nguồn và hướng dẫn chuyển
đổi ngoại tuyến đã kiểm chứng. Khi chuyển đổi, chọn đúng thư viện, định
danh, bố cục và ánh xạ tiếp điểm vật lý.
[Hướng dẫn chuyển đổi lịch sử](https://github.com/cirnetlab/cirnet-contracts/blob/602b6b29c73d7d384386f2e3a8248c766bf3f3fd/docs/vi/api/circuit-graph.md#di-trú-phiên-bản-cũ)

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
và nguồn gốc native. Kết quả là byte
được Format xác thực cùng nguồn trao đổi. Áp dụng qua giao dịch của dự án
để kiểm tra revision và cập nhật cụm lắp ráp phụ thuộc. Sửa vị trí, mô hình
vật lý và phần mở rộng cần thao tác từ bên sở hữu chuyên ngành.
[Consumer kiểm chứng độc lập](../../../tests/foundation_consumer/tests/integration.rs)

Interface có thể dùng DTO để xem trước dữ liệu nhập và hiển thị xung đột
revision. Remote quản lý định tuyến theo phiên bản và công bố. Simulator
và Hardware dùng profile hỗ trợ, quyết định thực thi và phân quyền riêng
của bên sở hữu. Dữ liệu đo, dây đã quan sát và kích thích lúc chạy nằm ngoài
trao đổi thiết kế đã soạn.

[Tài liệu lịch sử về đồ thị và trình biên tập](https://github.com/cirnetlab/cirnet-contracts/blob/602b6b29c73d7d384386f2e3a8248c766bf3f3fd/docs/vi/api/circuit-graph.md#phiên-bản-cũ)
