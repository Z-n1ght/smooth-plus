//! Deep links for the common settings and their Vietnamese, English and Polish names.
use super::*;
use smooth_core::search::fold;

pub(crate) fn active(st: &State) -> bool {
    !st.draft(Field::FindSetting).trim().is_empty()
}

pub(crate) struct Hit {
    pub page: Page,
    pub tab: usize,
    pub label: &'static str,
    pub widget: Option<Island>,
}

fn tab_title(p: Page, tab: usize) -> String {
    tab_names(p).get(tab).map_or_else(String::new, |t| tr(t).to_string())
}

fn results(query: &str) -> Vec<Hit> {
    let fold_text = |s: &str| s.chars().map(fold).collect::<String>();
    let query = fold_text(query);
    let mut hits = vec![];
    let mut add = |p: Page, tab: usize, name: &'static str, keywords: &str, widget: Option<Island>| {
        let where_text = if widget.is_some() { tr("Widgets").to_string() } else { format!("{} {}", page(p).1, tab_title(p, tab)) };
        let words = fold_text(&format!("{} {} {} {keywords}", tr(name), name, where_text));
        if query.split_whitespace().all(|word| words.contains(word)) {
            hits.push(Hit { page: p, tab, label: name, widget });
        }
    };
    use Page::*;
    for (p, tab, name, keywords) in [
        // Overview is reached through the same settings and their detail pages.
        (Appearance, 0, "Transparency", "độ mờ trong suốt xuyên qua dock chỉ còn biểu tượng icon opacity transparency kính nền alpha przezroczystość"),
        (Appearance, 0, "Material", "kính live wallpaper solid chất liệu"),
        (Appearance, 0, "Background colour", "màu nền color HEX tint"),
        (Appearance, 0, "Wallpaper blur", "blur làm mờ kính live hình nền rozmycie"),
        (Appearance, 0, "Corner radius", "bo góc độ tròn"),
        (Appearance, 0, "Border opacity", "viền border nét"),
        (Appearance, 0, "Shadow", "bóng đổ"),
        (Appearance, 0, "Accent", "màu nhấn accent"),
        (Appearance, 0, "Custom accent", "màu nhấn accent tuỳ chỉnh custom"),
        (Appearance, 0, "Improve readability", "dễ đọc readability"),
        (Appearance, 1, "Border thickness", "viền border dày"),
        (Appearance, 1, "Shadow spread", "bóng đổ spread"),
        (Appearance, 1, "Shadow offset", "bóng đổ offset"),
        (Appearance, 1, "Saturation", "độ bão hoà saturation"),
        (Appearance, 1, "Two-colour gradient", "chuyển sắc gradient"),
        (Appearance, 2, "Character", "tính cách chuyển động motion character"),
        (Appearance, 2, "Speed", "tốc độ chuyển động motion speed"),
        (Appearance, 2, "Panel animation", "thời gian mở panel animation duration"),
        (Appearance, 2, "Scroll long titles", "cuộn tiêu đề dài marquee"),
        (Appearance, 2, "Colour from the album cover", "màu bìa nhạc album colour"),
        (Appearance, 3, "Pause rules", "tạm dừng quy tắc automatic appearance rules"),
        (Appearance, 3, "Appearance", "quy tắc giao diện tự động automatic appearance schedule"),
        (Appearance, 3, "Maximized window", "cửa sổ maximize tối đa"),
        (Appearance, 3, "Maximized window opacity", "độ mờ cửa sổ maximize"),
        (Appearance, 3, "Wallpaper on battery", "hình nền khi dùng pin battery"),
        (Appearance, 3, "Disable magnification on battery", "tắt phóng to khi dùng pin"),
        (Appearance, 4, "Preset themes", "bộ giao diện mẫu preset chủ đề"),
        (Appearance, 4, "Compare presets", "so sánh preset compare"),
        (Appearance, 4, "Save a copy", "lưu preset"),
        (Appearance, 4, "Import preset", "nhập import preset"),
        (Appearance, 4, "Export current preset", "xuất export preset"),
        (Taskbar, 0, "Replace the taskbar", "thay thế taskbar windows thay thanh tác vụ"),
        (Taskbar, 0, "Hide by itself", "auto hide tự động ẩn ghim dock luôn hiện ẩn trong app"),
        (Taskbar, 0, "Keep space for the bar", "giữ chỗ taskbar reserve space"),
        (Taskbar, 0, "Floating panels", "bảng nổi floating panels"),
        (Taskbar, 0, "Step aside for games", "trò chơi game fullscreen ẩn khi chơi game"),
        (Taskbar, 0, "Search box on the taskbar", "ô tìm kiếm o tim kiem search box dock thanh tác vụ"),
        (Taskbar, 1, "Taskbar style", "thanh liền ngăn vạch ô rời taskbar style"),
        (Taskbar, 1, "Bar height", "chiều cao thanh dock height resize"),
        (Taskbar, 1, "App icon size", "kích thước icon dock app icon size to nhỏ phóng resize"),
        (Taskbar, 1, "Edge margin", "lề cạnh dock vertical position edge margin vị trí dọc"),
        (Taskbar, 1, "App icon spacing", "khoảng cách icon app spacing"),
        (Taskbar, 1, "Space between tiles", "khoảng cách giữa các ô khoảng cách nút tile spacing"),
        (Taskbar, 1, "Compact widgets", "widget gọn compact"),
        (Taskbar, 1, "Second row for widgets", "hai hàng 2 dòng xuống dòng wrap"),
        (Taskbar, 1, "Alignment", "taskbar alignment căn giữa trái phải canh giữa center left right"),
        (Taskbar, 1, "Center on", "căn giữa center on main group whole row"),
        (Taskbar, 1, "Touch screen edges", "chạm cạnh màn hình touch edges"),
        (Taskbar, 2, "Order from left to right", "thứ tự ô sắp xếp order drag"),
        (Taskbar, 2, "Lock dragging on the taskbar", "kéo thả thứ tự sắp xếp order drag lock"),
        (AppVisibility, 0, "Hide/show apps", "ẩn hiện dock thanh tác vụ theo app đang mở app đang dùng always show hide in app always hide visibility executable exe"),
        (Displays, 0, "On every screen", "monitor màn hình nhiều màn hình multi monitor every screen"),
        (Displays, 0, "App icons across screens", "nhiều màn hình multi monitor taskbar icon ứng dụng cửa sổ all taskbars main open window"),
        (Displays, 1, "Screen position", "vị trí màn hình place on the screen cạnh trên dưới trái phải dọc top bottom left right vertical"),
        (Displays, 1, "Taskbar size on this screen", "kích thước thanh trên màn hình này size on this screen"),
        (Displays, 1, "Taskbar alignment on this screen", "căn chỉnh thanh trên màn hình này taskbar alignment"),
        (Displays, 1, "Edge margin on this screen", "lề cạnh trên màn hình này edge margin"),
        (Displays, 1, "Tile spacing on this screen", "khoảng cách ô trên màn hình này tile spacing"),
        (Displays, 1, "Background opacity on this screen", "độ mờ nền trên màn hình này background opacity"),
        (Displays, 1, "Background colour on this screen", "màu nền trên màn hình này background colour"),
        (Displays, 1, "Material on this screen", "chất liệu trên màn hình này material"),
        (Displays, 1, "Open apps on this screen", "ứng dụng mở trên màn hình này open apps"),
        (Displays, 1, "System tray on this screen", "khay hệ thống trên màn hình này system tray"),
        (AppsWidgets, 0, "Chrome", "google gộp tách profile cửa sổ group windows trình duyệt"),
        (AppsWidgets, 0, "Edge", "gộp tách profile cửa sổ"),
        (AppsWidgets, 0, "Brave", "gộp tách profile cửa sổ"),
        (AppsWidgets, 0, "Show profile badges", "huy hiệu profile badge"),
        (AppsWidgets, 0, "Show window count", "đếm cửa sổ window count"),
        (AppsWidgets, 0, "Separate other apps by window", "tách ứng dụng theo cửa sổ separate windows"),
        (AppsWidgets, 0, "Multiple windows", "nhiều cửa sổ multiple windows"),
        (AppsWidgets, 0, "Middle click", "bấm chuột giữa middle click"),
        (AppsWidgets, 0, "Middle click action", "hành động chuột giữa middle click action"),
        (AppsWidgets, 0, "Magnify icons", "phóng đại icon zoom magnify"),
        (AppsWidgets, 0, "Window previews", "hover xem trước cửa sổ window previews"),
        (AppsWidgets, 0, "Hover delay", "độ trễ hover hover delay"),
        (AppsWidgets, 0, "Active indicator", "dấu ứng dụng đang chạy active indicator"),
        (AppsWidgets, 0, "Active app", "màu ứng dụng đang chạy active app"),
        (AppsWidgets, 0, "Running", "màu ứng dụng đang mở running"),
        (AppsWidgets, 0, "Needs attention", "màu cần chú ý alert attention"),
        (AppsWidgets, 0, "Icon folders", "thư mục gom nhóm icon folder"),
        (AppsWidgets, 0, "Names and badges", "alias tên ngắn huy hiệu profile names badges"),
        (AppsWidgets, 0, "Show names while pointing", "hiện tên khi trỏ chuột show names labels"),
        (AppsWidgets, 1, "Sample interval", "chu kỳ mẫu sample interval stats"),
        (HomeStart, 0, "Show Home tile", "lời chào buổi tối greeting hide ẩn ô home tên"),
        (HomeStart, 0, "Home display", "kiểu hiển thị Home tile greeting icon hide when idle"),
        (HomeStart, 0, "When idle", "khi rảnh idle date clock text"),
        (HomeStart, 0, "Custom text", "chữ tuỳ chỉnh custom text"),
        (HomeStart, 0, "Show name in greeting", "hiện tên trong lời chào greeting name"),
        (HomeStart, 0, "Short alerts", "cảnh báo ngắn volume codes notifications"),
        (HomeStart, 0, "Volume popup", "thời gian âm lượng popup volume"),
        (HomeStart, 0, "Show name in Home panel", "lời chào tên trong bảng Home"),
        (HomeStart, 0, "Music on the bar", "nhạc trên thanh home activity music"),
        (HomeStart, 0, "Timer and focus on the bar", "hẹn giờ tập trung trên thanh"),
        (HomeStart, 0, "Upcoming events on the bar", "sự kiện sắp tới trên thanh events"),
        (HomeStart, 0, "T3 Code on the bar", "t3 code agent trên thanh"),
        (HomeStart, 0, "Small changes", "caps lock num lock thay đổi nhỏ"),
        (HomeStart, 0, "Music in Home panel", "nhạc trong bảng Home music panel"),
        (HomeStart, 0, "Timer and focus in Home panel", "hẹn giờ tập trung trong bảng Home"),
        (HomeStart, 0, "Stash in Home panel", "stash clipboard trong bảng Home"),
        (HomeStart, 0, "To do in Home panel", "todo việc cần làm trong bảng Home"),
        (HomeStart, 0, "Notifications in Home panel", "thông báo trong bảng Home"),
        (HomeStart, 0, "Calendar in Home panel", "lịch trong bảng Home"),
        (HomeStart, 0, "Ring when the time is up", "chuông khi hết giờ ring timer"),
        (HomeStart, 0, "Quick timers", "hẹn giờ nhanh quick timer"),
        (HomeStart, 0, "Focus", "tập trung focus pomodoro"),
        (HomeStart, 0, "Break after focus", "nghỉ sau tập trung break"),
        (HomeStart, 1, "Search the web with", "tìm kiếm web engine google duckduckgo bing brave"),
        (HomeStart, 1, "Find files", "tìm tệp thư mục quét ổ đĩa file folder search scan"),
        (HomeStart, 1, "Windows settings", "cài đặt windows nhóm settings groups system devices network personalization gaming accessibility privacy update"),
        (HomeStart, 1, "Show recent files", "tệp gần đây recent files"),
        (HomeStart, 1, "Show all apps", "tất cả ứng dụng all apps"),
        (HomeStart, 1, "App view", "kiểu xem ứng dụng app view grid list"),
        (TrayAlerts, 0, "Tray icons", "khay hệ thống icon ẩn ghim system tray"),
        (TrayAlerts, 0, "Position", "khay hệ thống ghim phải system tray position"),
        (TrayAlerts, 0, "Show hidden icons button", "nút ẩn icon hidden icons chevron"),
        (TrayAlerts, 0, "Columns", "số cột columns"),
        (TrayAlerts, 0, "Show on the bar", "chọn icon khay trên thanh tray icons"),
        (TrayAlerts, 0, "Tray icon size", "kích thước icon khay tray size"),
        (TrayAlerts, 0, "Icon spacing", "khoảng cách icon khay icon spacing"),
        (TrayAlerts, 0, "Rows in the menu", "số hàng rows menu"),
        (TrayAlerts, 0, "Visible icon limit", "giới hạn icon hiện visible limit"),
        (TrayAlerts, 0, "Keyboard layout", "bố cục bàn phím keyboard layout"),
        (TrayAlerts, 0, "Touch keyboard", "bàn phím cảm ứng touch keyboard"),
        (TrayAlerts, 0, "Network", "mạng network"),
        (TrayAlerts, 0, "Volume", "âm lượng loa volume"),
        (TrayAlerts, 0, "Volume per scroll", "âm lượng mỗi lần cuộn volume step"),
        (TrayAlerts, 0, "Battery", "pin battery"),
        (TrayAlerts, 0, "Battery percentage", "phần trăm pin battery percent"),
        (TrayAlerts, 0, "Privacy indicators", "mic camera vị trí privacy indicators"),
        (TrayAlerts, 0, "Date and time", "đồng hồ lịch giờ giây clock seconds timezone"),
        (TrayAlerts, 0, "Clock layout", "bố cục đồng hồ clock layout"),
        (TrayAlerts, 0, "Show seconds", "hiện giây seconds"),
        (TrayAlerts, 0, "Clock", "định dạng đồng hồ clock 24h 12h"),
        (TrayAlerts, 0, "Second time zone", "múi giờ thứ hai time zone"),
        (TrayAlerts, 0, "Notification bell", "chuông thông báo notification bell"),
        (TrayAlerts, 0, "Show desktop", "hiện màn hình desktop"),
        (TrayAlerts, 0, "System button order", "thứ tự nút hệ thống system button order"),
        (TrayAlerts, 1, "Quick settings tiles", "bảng nhanh quick settings tiles win a"),
        (TrayAlerts, 1, "Bluetooth devices", "bluetooth device name icon customize thiết bị"),
        (TrayAlerts, 2, "Do not disturb", "không làm phiền do not disturb dnd"),
        (TrayAlerts, 2, "Show in the pill", "hiện trong pill notifications"),
        (TrayAlerts, 2, "For how long", "thời gian hiện thông báo notification duration"),
        (TrayAlerts, 2, "Offer login codes", "mã đăng nhập login codes"),
        (TrayAlerts, 2, "Screenshots", "ảnh chụp màn hình screenshots"),
        (TrayAlerts, 2, "Downloads", "tải xuống downloads"),
        (TrayAlerts, 2, "Windows shows its own banners too", "thông báo windows notifications"),
        (Shortcuts, 0, "Windows key", "phím windows win key start"),
        (Shortcuts, 0, "Alt+Tab", "chuyển cửa sổ alt tab"),
        (Shortcuts, 0, "Volume keys", "phím âm lượng media keys"),
        (Shortcuts, 0, "Win+V", "clipboard what you copied win v"),
        (Shortcuts, 0, "Ctrl + Alt shortcuts", "phím tắt ctrl alt số home preset"),
        (Shortcuts, 0, "All shortcuts", "tất cả phím tắt shortcuts"),
        (DataAccounts, 0, "T3 Code", "t3 code ai limits hạn mức"),
        (DataAccounts, 0, "Claude Code", "claude ai limits hạn mức"),
        (DataAccounts, 0, "Codex", "codex ai limits hạn mức"),
        (DataAccounts, 0, "Antigravity limits", "antigravity agy quota limits ai"),
        (DataAccounts, 0, "Something else", "nguồn giới hạn json https limits source"),
        (DataAccounts, 0, "How much to show", "hiển thị trên thanh ai detail"),
        (DataAccounts, 0, "Numbers and rings show", "số vòng tròn ai count"),
        (DataAccounts, 0, "Which limit", "giới hạn nào ai number"),
        (DataAccounts, 0, "Time until reset", "thời gian reset ai widget"),
        (DataAccounts, 0, "Hide without data", "ẩn khi không có dữ liệu ai widget"),
        (DataAccounts, 0, "Tell me about my limits", "cảnh báo hạn mức ai warn"),
        (DataAccounts, 0, "Agents", "t3 code agents thông báo agent"),
        (DataAccounts, 1, "Town", "thành phố thời tiết weather town"),
        (DataAccounts, 1, "Units", "đơn vị nhiệt độ weather units"),
        (DataAccounts, 1, "Calendars", "lịch calendars ics"),
        (DataAccounts, 1, "Add a calendar", "thêm lịch add calendar"),
        (DataAccounts, 1, "GitHub", "github tài khoản contributions"),
        (DataAccounts, 2, "Presentation mode", "trình chiếu chia sẻ riêng tư presentation mode"),
        (DataAccounts, 2, "Remember what I copy", "clipboard nhớ nội dung đã copy stash"),
        (DataAccounts, 2, "Forget copied things after", "quên bộ nhớ tạm clipboard forget"),
        (DataAccounts, 2, "Your data", "dữ liệu thư mục data folder"),
        (System, 0, "Language", "ngôn ngữ tiếng việt english polski"),
        (System, 0, "What to call you", "tên hiển thị gọi bạn name"),
        (System, 0, "Interface size", "kích thước giao diện size"),
        (System, 0, "Week starts on Monday", "tuần bắt đầu thứ hai week monday"),
        (System, 0, "Start with Windows", "khởi động cùng windows startup"),
        (System, 1, "Look for new versions", "cập nhật update version"),
        (System, 1, "Reset all settings", "đặt lại tất cả reset all"),
        (System, 1, "Uninstall", "gỡ cài đặt xóa xoá remove uninstall odinstaluj"),
        (System, 2, "Taskbar reservation", "vùng taskbar được giữ chỗ reservation"),
        (System, 2, "Displays and DPI", "diagnostics display DPI màn hình"),
        (System, 2, "Resource sampling", "diagnostics tài nguyên CPU RAM mẫu"),
    ] {
        add(p, tab, name, keywords, None);
    }
    for &i in widget::TILES {
        let extra = match i {
            Island::Disk => "disk drive ổ đĩa dung lượng disk display",
            Island::Network => "network tốc độ mạng upload download mbps",
            Island::Cpu => "cpu bộ xử lý đồ thị",
            Island::Memory => "ram bộ nhớ đồ thị",
            Island::Gpu => "graphics gpu card load vram temperature nhiệt độ GPU display",
            Island::Ai => "codex claude ai reset hạn mức",
            _ => island_name(i),
        };
        add(AppsWidgets, 1, "Show on the bar", &format!("widget ẩn hiện {extra}"), Some(i));
    }
    hits
}

pub(crate) fn first(query: &str) -> Option<Command> {
    results(query).into_iter().next().map(|h| Command::Find(h.page, h.tab, h.label, h.widget))
}

pub(super) fn rows(l: &mut List) {
    let hits = results(l.ui.st.draft(Field::FindSetting));
    if hits.is_empty() {
        l.note(tr("No matching settings"));
    }
    for h in hits {
        let (title, section) = if let Some(i) = h.widget {
            (tile(i).1.to_string(), tr("Widgets").to_string())
        } else {
            let tab = tab_title(h.page, h.tab);
            let section = if tab.is_empty() { page(h.page).1.to_string() } else { format!("{} › {}", page(h.page).1, tab) };
            (tr(h.label).to_string(), section)
        };
        let title = title.as_str();
        if let Some(mut q) = l.row(title, &section, 76.0) {
            l.ui.button(q.cut_right(72.0).center(70.0, 30.0), None, tr("Open"), Kind::Normal, Command::Find(h.page, h.tab, h.label, h.widget).into());
        }
    }
}

#[test]
fn common_queries_reach_their_controls() {
    for (q, expected) in [
        ("độ mờ", "Transparency"),
        ("trong suot", "Transparency"),
        ("xuyen qua dock", "Transparency"),
        ("mau nen", "Background colour"),
        ("Blur", "Wallpaper blur"),
        ("loi chao", "Show Home tile"),
        ("Chrome", "Chrome"),
        ("tach profile", "Chrome"),
        ("căn giữa", "Alignment"),
        ("khoảng cách icon", "App icon spacing"),
        ("độ mờ nền trên màn hình", "Background opacity on this screen"),
        ("trình chiếu", "Presentation mode"),
    ] {
        assert_eq!(results(q)[0].label, expected, "{q}");
    }
}
