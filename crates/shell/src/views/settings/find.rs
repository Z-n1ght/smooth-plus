//! Deep links for the common settings and their Vietnamese, English and Polish names.
use super::*;
use smooth_core::search::fold;

pub(crate) fn active(st: &State) -> bool {
    !st.draft(Field::FindSetting).trim().is_empty()
}

fn results(query: &str) -> Vec<(Page, &'static str, Option<Island>)> {
    let fold_text = |s: &str| s.chars().map(fold).collect::<String>();
    let query = fold_text(query);
    let mut hits = vec![];
    let mut add = |p, name: &'static str, keywords: &str, widget: Option<Island>| {
        let section = widget.map_or(page(p).1, |i| tile(i).1);
        let words = fold_text(&format!("{} {} {} {keywords}", tr(name), name, section));
        if query.split_whitespace().all(|word| words.contains(word)) {
            hits.push((p, name, widget));
        }
    };
    use Page::*;
    for (p, name, keywords) in [
        (Look, "Background opacity", "độ mờ trong suốt transparency kính nền alpha przezroczystość"),
        (Look, "Transparency", "độ trong suốt xuyên qua dock chỉ còn biểu tượng icon"),
        (Look, "Background colour", "màu nền color HEX tint"),
        (Look, "Wallpaper blur", "blur làm mờ kính live hình nền rozmycie"),
        (Look, "Material", "kính live wallpaper solid"),
        (Look, "Corner radius", "bo góc độ tròn"),
        (Look, "Border opacity", "viền border nét"),
        (Look, "Shadow", "bóng đổ"),
        (Look, "Dock vertical position", "cao thấp nâng hạ dock vị trí lề cạnh màn hình vertical position edge margin"),
        (Look, "Dock icon size", "kích thước icon dock to nhỏ phóng size resize app icon"),
        (Look, "Dock height", "chiều cao kích thước toàn bộ thanh dock thu nhỏ phóng dock height resize"),
        (Look, "Two-colour gradient", "chuyển sắc gradient"),
        (Look, "Custom accent", "màu nhấn accent"),
        (Look, "Presets", "preset chủ đề lưu nhập xuất import export"),
        (Look, "Theme", "sáng tối dark light"),
        (Look, "Typeface", "phông chữ font"),
        (Look, "Panel animation", "thời gian mở panel duration"),
        (Look, "Motion", "chuyển động animation"),
        (Bar, "Volume popup", "thời gian âm lượng popup"),
        (Bar, "Show Home tile", "lời chào buổi tối greeting hide ẩn ô home tên"),
        (Bar, "Taskbar alignment", "căn giữa trái phải canh giữa center left right"),
        (Bar, "Search box on the taskbar", "ô tìm kiếm o tim kiem search box dock thanh tác vụ"),
        (Bar, "System tray", "khay hệ thống ghim phải"),
        (Bar, "Second row for widgets", "hai hàng 2 dòng xuống dòng wrap"),
        (Bar, "Taskbar style", "thanh liền ngăn vạch ô rời"),
        (Bar, "Space between tiles", "khoảng cách nút"),
        (Bar, "Lock dragging on the taskbar", "kéo thả thứ tự sắp xếp order drag"),
        (Bar, "Place on the screen", "cạnh trên dưới trái phải dọc top bottom left right vertical"),
        (Bar, "Hide by itself", "auto hide tự động ẩn ghim dock luôn hiện ẩn trong app"),
        (Bar, "On every screen", "monitor màn hình"),
        (Bar, "App icons across screens", "nhiều màn hình multi monitor taskbar icon ứng dụng cửa sổ all taskbars main open window"),
        (Apps, "Chrome", "google gộp tách profile cửa sổ group windows trình duyệt"),
        (Apps, "Edge", "gộp tách profile cửa sổ"),
        (Apps, "Brave", "gộp tách profile cửa sổ"),
        (Apps, "Window previews", "hover xem trước cửa sổ"),
        (Apps, "Magnify icons", "phóng đại zoom"),
        (Apps, "Active indicator", "dấu ứng dụng đang chạy"),
        (Apps, "Middle click", "bấm chuột giữa"),
        (Apps, "Icon folders", "thư mục gom nhóm icon folder"),
        (Apps, "Names and badges", "alias tên ngắn huy hiệu profile"),
        (SystemTray, "Date and time", "đồng hồ lịch giờ giây clock seconds timezone"),
        (SystemTray, "Volume", "âm lượng loa volume"),
        (SystemTray, "Tray icons", "khay hệ thống icon ẩn ghim"),
        (SystemTray, "System button order", "thứ tự nút hệ thống"),
        (Home, "Show name in Home panel", "lời chào tên"),
        (Context, "Presentation mode", "trình chiếu chia sẻ riêng tư"),
        (Context, "Screens", "màn hình monitor"),
        (Context, "Automatic appearance", "quy tắc pin thay đổi giao diện ban đêm"),
        (General, "Language", "ngôn ngữ tiếng việt"),
        (Search, "Find files", "tìm tệp thư mục quét ổ đĩa file folder search scan"),
        (Search, "Windows settings", "cài đặt windows nhóm settings groups system devices network personalization gaming accessibility privacy update"),
        (General, "Start with Windows", "khởi động cùng windows"),
        (About, "Uninstall", "gỡ cài đặt xóa xoá remove uninstall odinstaluj"),
        (General, "What to call you", "tên hiển thị"),
        (General, "Step aside for games", "trò chơi game fullscreen"),
        (Diagnostics, "Diagnostics", "diagnostics startup DPI display taskbar reserved resources sample status"),
        (Widgets, "GPU display", "graphics card gpu load memory temperature"),
        (Ai, "Antigravity limits", "antigravity agy quota limits ai"),
        (Quick, "Bluetooth devices", "bluetooth device name icon customize"),
        (Look, "Compare presets", "compare presets theme layout"),
    ] {
        add(p, name, keywords, None);
    }
    for &i in widget::TILES {
        let extra = match i {
            Island::Disk => "disk drive ổ đĩa dung lượng",
            Island::Network => "network tốc độ mạng upload download mbps",
            Island::Cpu => "cpu bộ xử lý đồ thị",
            Island::Memory => "ram bộ nhớ đồ thị",
            Island::Gpu => "graphics gpu card load vram temperature nhiệt độ",
            Island::Ai => "codex claude ai reset hạn mức",
            _ => island_name(i),
        };
        add(Widgets, "Show on the bar", &format!("widget ẩn hiện {extra}"), Some(i));
    }
    hits
}

pub(crate) fn first(query: &str) -> Option<Command> {
    results(query).into_iter().next().map(|(p, label, i)| Command::Find(p, label, i))
}

pub(super) fn rows(l: &mut List) {
    let hits = results(l.ui.st.draft(Field::FindSetting));
    if hits.is_empty() {
        l.note(tr("No matching settings"));
    }
    for (p, label, widget) in hits {
        let (title, section) = widget.map_or((tr(label), page(p).1), |i| (tile(i).1, tr("Widgets")));
        l.button(title, section, tr("Open"), Command::Find(p, label, widget).into());
    }
}

#[test]
fn common_queries_reach_their_controls() {
    for (q, expected) in [
        ("độ mờ", "Background opacity"),
        ("trong suot", "Background opacity"),
        ("xuyen qua dock", "Transparency"),
        ("mau nen", "Background colour"),
        ("Blur", "Wallpaper blur"),
        ("loi chao", "Show Home tile"),
        ("Chrome", "Chrome"),
        ("tach profile", "Chrome"),
        ("căn giữa", "Taskbar alignment"),
    ] {
        assert_eq!(results(q)[0].1, expected);
    }
}
