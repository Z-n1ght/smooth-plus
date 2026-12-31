//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::{calc, quickadd, search};

/// Groups of pages in Windows Settings, so people can switch off parts they never search for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    System,
    Devices,
    Network,
    Personalization,
    Apps,
    Accounts,
    Time,
    Gaming,
    Accessibility,
    Privacy,
    Update,
}
impl Group {
    fn enabled(self, s: &smooth_core::config::SettingsSearch) -> bool {
        match self {
            Group::System => s.system,
            Group::Devices => s.devices,
            Group::Network => s.network,
            Group::Personalization => s.personalization,
            Group::Apps => s.apps,
            Group::Accounts => s.accounts,
            Group::Time => s.time,
            Group::Gaming => s.gaming,
            Group::Accessibility => s.accessibility,
            Group::Privacy => s.privacy,
            Group::Update => s.update,
        }
    }
}
struct WinPage {
    title: &'static str,
    url: &'static str,
    icon: char,
    group: Group,
    /// Other names and words people type, separated by `|`.
    aliases: &'static str,
}
const fn entry(title: &'static str, url: &'static str, icon: char, group: Group, aliases: &'static str) -> WinPage {
    WinPage { title, url, icon, group, aliases }
}
/// Pages of Windows Settings people look for, with words they might type.
const PAGES: &[WinPage] = &[
    // System
    entry("Display", "ms-settings:display", g::SCREEN, Group::System, "brightness|do sang|screen|man hinh|resolution|do phan giai|refresh rate|tan so quet|scale|hdr"),
    entry("Sound", "ms-settings:sound", g::SPEAKER, Group::System, "volume|am luong|am thanh|loa|speaker|audio|output|input"),
    entry("Notifications", "ms-settings:notifications", g::BELL, Group::System, "thong bao|notification|banner"),
    entry("Focus", "ms-settings:quiethours", g::MOON, Group::System, "do not disturb|dnd|focus assist|tap trung|khong lam phien|quiet hours"),
    entry("Power and sleep", "ms-settings:powersleep", g::POWER, Group::System, "nguon|sleep|ngu|power mode|che do ngu|pin"),
    entry("Battery", "ms-settings:batterysaver", g::POWER, Group::System, "pin|battery saver|tiet kiem pin|battery"),
    entry("Storage", "ms-settings:storagesense", g::DISK, Group::System, "luu tru|storage sense|disk|o dia|dung luong|storage"),
    entry("Multitasking", "ms-settings:multitasking", g::APPS, Group::System, "da nhiem|snap|chia man hinh|multitasking"),
    entry("Clipboard", "ms-settings:clipboard", g::STASH, Group::System, "bo nho tam|clipboard|copy|paste|dan"),
    entry("Remote Desktop", "ms-settings:remotedesktop", g::SCREEN, Group::System, "dieu khien tu xa|remote desktop|rdp"),
    entry("About this PC", "ms-settings:about", g::INFO, Group::System, "thong tin pc|about|may tinh|thong so may|system info"),
    entry("Activation", "ms-settings:activation", g::KEY, Group::System, "kich hoat|activation|ban quyen|license|product key"),
    entry("Recovery", "ms-settings:recovery", g::RESTART, Group::System, "khoi phuc|recovery|reset pc|dat lai may"),
    entry("Troubleshoot", "ms-settings:troubleshoot", g::SETTINGS, Group::System, "khac phuc su co|troubleshoot|sua loi"),
    entry("Nearby sharing", "ms-settings:nearbysharing", g::LINK, Group::System, "chia se gan|nearby sharing|nearby share"),
    entry("Projecting to this PC", "ms-settings:project", g::CAST, Group::System, "chieu man hinh|project|wireless display|miracast"),
    entry("Optional features", "ms-settings:optionalfeatures", g::APPS, Group::System, "tinh nang tuy chon|optional features|windows features"),
    entry("Graphics settings", "ms-settings:display-advancedgraphics", g::SPEED, Group::System, "do hoa|graphics|gpu|card man hinh"),
    entry("Night light", "ms-settings:nightlight", g::NIGHT, Group::System, "anh sang dem|night light|blue light|loc anh sang xanh"),
    // Bluetooth and devices
    entry("Bluetooth and devices", "ms-settings:bluetooth", g::BLUETOOTH, Group::Devices, "bluetooth|thiet bi|devices"),
    entry("Devices", "ms-settings:connecteddevices", g::SETTINGS, Group::Devices, "thiet bi ket noi|connected devices|devices"),
    entry("Printers and scanners", "ms-settings:printers", g::FILE, Group::Devices, "may in|may quet|printer|scanner|printers"),
    entry("Mouse", "ms-settings:mousetouchpad", g::SETTINGS, Group::Devices, "chuot|mouse|con tro|pointer"),
    entry("Touchpad", "ms-settings:devices-touchpad", g::SETTINGS, Group::Devices, "touchpad|ban di dong|di dong"),
    entry("Pen & Windows Ink", "ms-settings:pen", g::EDIT, Group::Devices, "but|pen|windows ink|viet tay|but cam ung"),
    entry("AutoPlay", "ms-settings:autoplay", g::PLAY, Group::Devices, "tu dong phat|autoplay|usb"),
    entry("USB", "ms-settings:usb", g::SETTINGS, Group::Devices, "usb|cong ket noi|usb settings"),
    entry("Phones", "ms-settings:mobile-devices", g::APPS, Group::Devices, "dien thoai|phone|phone link|mobile devices"),
    // Network and internet
    entry("Network and internet", "ms-settings:network", g::NETWORK, Group::Network, "mang|internet|network|ket noi mang"),
    entry("Wi-Fi", "ms-settings:network-wifi", g::WIFI[4], Group::Network, "wifi|wi-fi|mang khong day|wireless"),
    entry("Ethernet", "ms-settings:network-ethernet", g::ETHERNET, Group::Network, "mang day|ethernet|lan|cap mang"),
    entry("VPN", "ms-settings:network-vpn", g::SHIELD, Group::Network, "vpn|mang rieng|mang ao"),
    entry("Proxy", "ms-settings:network-proxy", g::GLOBE, Group::Network, "proxy|may chu trung gian"),
    entry("Dial-up", "ms-settings:network-dialup", g::GLOBE, Group::Network, "quay so|dial up|dialup"),
    entry("Mobile hotspot", "ms-settings:network-mobilehotspot", g::WIFI[4], Group::Network, "diem truy cap|hotspot|phat wifi|chia se mang"),
    entry("Airplane mode", "ms-settings:network-airplanemode", g::WIFI[4], Group::Network, "che do may bay|airplane mode|may bay"),
    entry("Advanced network settings", "ms-settings:network-advancedsettings", g::NETWORK, Group::Network, "mang nang cao|advanced network|adapter|reset mang"),
    entry("Data usage", "ms-settings:datausage", g::NETWORK, Group::Network, "dung du lieu|data usage|du lieu mang"),
    entry("Cellular", "ms-settings:network-cellular", g::NETWORK, Group::Network, "4g|5g|sim|cellular|mang di dong"),
    // Personalization
    entry("Wallpaper", "ms-settings:personalization-background", g::PICTURE, Group::Personalization, "hinh nen|wallpaper|background|anh nen"),
    entry("Colours", "ms-settings:personalization-colors", g::BRUSH, Group::Personalization, "mau sac|colors|colours|dark mode|light mode|che do toi|mau"),
    entry("Themes", "ms-settings:themes", g::BRUSH, Group::Personalization, "chu de|themes|giao dien|theme"),
    entry("Lock screen", "ms-settings:lockscreen", g::LOCK, Group::Personalization, "man hinh khoa|lock screen|khoa man hinh"),
    entry("Start", "ms-settings:personalization-start", g::HOME, Group::Personalization, "menu start|start menu|man hinh start"),
    entry("Taskbar", "ms-settings:taskbar", g::APPS, Group::Personalization, "thanh tac vu|taskbar|thanh taskbar"),
    entry("Fonts", "ms-settings:fonts", g::TEXT, Group::Personalization, "phong chu|fonts|chu|font"),
    entry("Touch keyboard", "ms-settings:personalization-touchkeyboard", g::KEYBOARD, Group::Personalization, "ban phim cam ung|touch keyboard|ban phim ao"),
    // Apps
    entry("Installed apps", "ms-settings:appsfeatures", g::APPS, Group::Apps, "app da cai|installed apps|go cai dat|uninstall|apps features"),
    entry("Default apps", "ms-settings:defaultapps", g::APPS, Group::Apps, "app mac dinh|default apps|ung dung mac dinh"),
    entry("Startup apps", "ms-settings:startupapps", g::APPS, Group::Apps, "app khoi dong|startup apps|khoi dong cung windows"),
    entry("Advanced app settings", "ms-settings:advanced-apps", g::APPS, Group::Apps, "cai dat app nang cao|advanced app|alias|app execution"),
    entry("Offline maps", "ms-settings:maps", g::GLOBE, Group::Apps, "ban do ngoai tuyen|offline maps|ban do|maps"),
    entry("Apps for websites", "ms-settings:appsforwebsites", g::GLOBE, Group::Apps, "ung dung cho website|apps for websites|website"),
    entry("Video playback", "ms-settings:videoplayback", g::PLAY, Group::Apps, "phat video|video playback|video"),
    // Accounts
    entry("Accounts", "ms-settings:yourinfo", g::PERSON, Group::Accounts, "tai khoan|account|thong tin ca nhan|your info"),
    entry("Sign-in options", "ms-settings:signinoptions", g::LOCK, Group::Accounts, "dang nhap|mat khau|windows hello|pin|sign in|sign-in"),
    entry("Email & accounts", "ms-settings:emailandaccounts", g::GLOBE, Group::Accounts, "email|tai khoan email|email accounts"),
    entry("Family & other users", "ms-settings:otherusers", g::PERSON, Group::Accounts, "gia dinh|nguoi dung khac|family|other users"),
    entry("Access work or school", "ms-settings:workplace", g::GLOBE, Group::Accounts, "cong ty|truong hoc|work|school|workplace"),
    entry("Windows backup", "ms-settings:backup", g::RESTART, Group::Accounts, "sao luu|backup|windows backup"),
    entry("Sync your settings", "ms-settings:sync", g::RESTART, Group::Accounts, "dong bo|sync|sync settings"),
    // Time and language
    entry("Language and region", "ms-settings:regionlanguage", g::GLOBE, Group::Time, "ngon ngu|khu vuc|language|region|tieng viet"),
    entry("Date and time", "ms-settings:dateandtime", g::CLOCK, Group::Time, "ngay gio|date|time|mui gio|timezone|dong ho"),
    entry("Keyboard", "ms-settings:typing", g::KEYBOARD, Group::Time, "ban phim|keyboard|typing|go chu|autocorrect|chinh ta"),
    entry("Speech", "ms-settings:speech", g::SPEAKER, Group::Time, "giong noi|speech|nhan dang giong noi|voice"),
    // Gaming
    entry("Game Bar", "ms-settings:gaming-gamebar", g::PLAY, Group::Gaming, "xbox game bar|game bar|thanh tro choi"),
    entry("Game Mode", "ms-settings:gaming-gamemode", g::SPEED, Group::Gaming, "game mode|che do tro choi|che do game"),
    entry("Captures", "ms-settings:gaming-gamedvr", g::CAMERA, Group::Gaming, "ghi hinh|captures|game dvr|quay man hinh"),
    entry("Xbox networking", "ms-settings:gaming-xboxnetworking", g::NETWORK, Group::Gaming, "mang xbox|xbox networking|nat|xbox live"),
    // Accessibility
    entry("Accessibility", "ms-settings:easeofaccess", g::ACCESS, Group::Accessibility, "tro nang|accessibility|ease of access"),
    entry("Magnifier", "ms-settings:easeofaccess-magnifier", g::SEARCH, Group::Accessibility, "kinh lup|magnifier|zoom|phong to"),
    entry("Narrator", "ms-settings:easeofaccess-narrator", g::SPEAKER, Group::Accessibility, "trinh doc man hinh|narrator|doc man hinh"),
    entry("Colour filters", "ms-settings:easeofaccess-colorfilter", g::BRUSH, Group::Accessibility, "bo loc mau|color filters|mau"),
    entry("Contrast themes", "ms-settings:easeofaccess-highcontrast", g::BRUSH, Group::Accessibility, "tuong phan|contrast themes|high contrast"),
    entry("Text size", "ms-settings:easeofaccess-display", g::TEXT, Group::Accessibility, "co chu|text size|kich thuoc chu"),
    entry("Visual effects", "ms-settings:easeofaccess-visualeffects", g::SETTINGS, Group::Accessibility, "hieu ung hinh anh|visual effects|trong suot|animation"),
    entry("Mouse pointer", "ms-settings:easeofaccess-mousepointer", g::SETTINGS, Group::Accessibility, "con tro chuot|mouse pointer|con tro"),
    entry("On-screen keyboard", "ms-settings:easeofaccess-keyboard", g::KEYBOARD, Group::Accessibility, "ban phim man hinh|on-screen keyboard|osk|ban phim ao"),
    entry("Captions", "ms-settings:easeofaccess-closedcaption", g::TEXT, Group::Accessibility, "phu de|captions|live captions"),
    entry("Mono audio", "ms-settings:easeofaccess-audio", g::SPEAKER, Group::Accessibility, "am thanh mono|mono audio|am thanh"),
    // Privacy and security
    entry("Privacy and security", "ms-settings:privacy", g::SHIELD, Group::Privacy, "quyen rieng tu|bao mat|privacy|security"),
    entry("Windows Security", "windowsdefender:", g::SHIELD, Group::Privacy, "bao mat windows|windows security|defender|trung tam bao mat"),
    entry("Virus & threat protection", "windowsdefender://threat", g::SHIELD, Group::Privacy, "virus|bao ve moi de doc|threat protection|defender"),
    entry("Firewall & network protection", "windowsdefender://firewall", g::SHIELD, Group::Privacy, "tuong lua|firewall|bao ve mang"),
    entry("App & browser control", "windowsdefender://appbrowser", g::SHIELD, Group::Privacy, "kiem soat ung dung|trinh duyet|app browser control|smartscreen"),
    entry("Device security", "windowsdefender://devicesecurity", g::SHIELD, Group::Privacy, "bao mat thiet bi|device security|tpm|secure boot"),
    entry("Location", "ms-settings:privacy-location", g::PLACE, Group::Privacy, "vi tri|location|dinh vi"),
    entry("Camera", "ms-settings:privacy-webcam", g::CAMERA, Group::Privacy, "camera|webcam|may anh"),
    entry("Microphone", "ms-settings:privacy-microphone", g::MIC, Group::Privacy, "microphone|mic|thu am"),
    entry("General privacy", "ms-settings:privacy-general", g::SHIELD, Group::Privacy, "quyen rieng tu chung|general privacy|advertising id|quang cao"),
    entry("Account info", "ms-settings:privacy-accountinfo", g::PERSON, Group::Privacy, "thong tin tai khoan|account info|ten anh dai dien"),
    entry("Contacts", "ms-settings:privacy-contacts", g::PERSON, Group::Privacy, "danh ba|contacts|danh ba lien lac"),
    entry("Calendar", "ms-settings:privacy-calendar", g::CALENDAR, Group::Privacy, "lich|calendar"),
    entry("Phone calls", "ms-settings:privacy-phonecalls", g::SPEAKER, Group::Privacy, "cuoc goi|phone calls|dien thoai"),
    entry("Call history", "ms-settings:privacy-callhistory", g::CLOCK, Group::Privacy, "lich su cuoc goi|call history"),
    entry("Email", "ms-settings:privacy-email", g::GLOBE, Group::Privacy, "email|thu dien tu"),
    entry("Messaging", "ms-settings:privacy-messaging", g::TEXT, Group::Privacy, "tin nhan|messaging|sms"),
    entry("Radios", "ms-settings:privacy-radios", g::WIFI[4], Group::Privacy, "radio|song vo tuyen|radios"),
    entry("Other devices", "ms-settings:privacy-customdevices", g::SETTINGS, Group::Privacy, "thiet bi khac|other devices|thiet bi"),
    entry("File system", "ms-settings:privacy-broadfilesystemaccess", g::FOLDER, Group::Privacy, "he thong tep|file system|truy cap tep"),
    entry("Background apps", "ms-settings:privacy-backgroundapps", g::APPS, Group::Privacy, "ung dung nen|background apps|chay nen"),
    entry("Activity history", "ms-settings:privacy-activityhistory", g::CLOCK, Group::Privacy, "lich su hoat dong|activity history"),
    entry("Search permissions", "ms-settings:search-permissions", g::SEARCH, Group::Privacy, "quyen tim kiem|windows search|search permissions|index"),
    entry("Find my device", "ms-settings:findmydevice", g::PLACE, Group::Privacy, "tim thiet bi|find my device|dinh vi thiet bi"),
    entry("Device encryption", "ms-settings:deviceencryption", g::LOCK, Group::Privacy, "ma hoa thiet bi|device encryption|bitlocker|ma hoa"),
    entry("For developers", "ms-settings:developers", g::CODE, Group::Privacy, "nha phat trien|for developers|developer mode|che do phat trien"),
    // Windows Update
    entry("Windows Update", "ms-settings:windowsupdate", g::RESTART, Group::Update, "cap nhat windows|windows update|update|cai ban moi"),
    entry("Update history", "ms-settings:windowsupdate-history", g::CLOCK, Group::Update, "lich su cap nhat|update history"),
    entry("Advanced options", "ms-settings:windowsupdate-options", g::SETTINGS, Group::Update, "tuy chon nang cao|advanced options|windows update options"),
    entry("Windows Insider Program", "ms-settings:windowsinsider", g::GLOBE, Group::Update, "insider|windows insider|ban thu nghiem"),
    entry("Delivery optimization", "ms-settings:windowsupdate-deliveryoptimization", g::NETWORK, Group::Update, "toi uu phan phoi|delivery optimization|tai cap nhat"),
];

fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score }
}

pub fn app_hit(st: &State, id: &str, score: i32) -> Hit {
    let key = st.cfg.bar.icons.get(id).cloned().unwrap_or(id.into());
    let game = id.starts_with("steam:");
    let mut h = hit(&st.app_name(id), "", IconRef::App(key), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = with_app(st, id).concat();
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    let a = st.app(id);
    let act = match a {
        // A pinned program goes by its path.
        None if id.contains(":\\") => Act::Reveal(id.into()),
        Some(a) if a.target.contains(":\\") => Act::Reveal(a.target.clone()),
        Some(a) if !a.place.is_empty() => Act::Url(a.place.clone()),
        _ => return None,
    };
    Some((g::FOLDER, tr("Open file location"), act))
}
/// What else can be done with an app: to run it, to have it at hand, to be rid of it.
pub fn with_app(st: &State, id: &str) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(place(st, id));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let start = crate::views::start::pinned(st).iter().any(|p| p == id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    let bar = st.pins().iter().any(|p| p == id);
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match st.app(id).map_or(&Remove::No, |a| &a.remove) {
        Remove::No => vec![],
        // Steam asks by itself, and the list of Windows has a button of its own.
        Remove::Steam(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Uninstall(id.into()))],
        Remove::List => vec![(g::DELETE, tr("Uninstall…"), Act::Url("ms-settings:appsfeatures".into()))],
        Remove::Package(_) | Remove::Entry(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Open(What::Menu(Menu::Uninstall(id.into()))))],
    };
    [run, v, gone]
}
/// After something was pinned or unpinned, with the results still on the screen.
pub fn pins_changed(st: &mut State) {
    let more: Vec<_> = st.results.iter().map(|h| if let Act::Launch(id) = &h.act { Some(with_app(st, id).concat()) } else { None }).collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
pub fn file_hit(f: &smooth_platform::files::Hit) -> Hit {
    let dir = std::path::Path::new(&f.path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let mut h = hit(&f.name, &dir, IconRef::File(f.path.clone()), if f.folder { tr("Folder") } else { tr("File") }, Act::Url(f.path.clone()), 60);
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone()))];
    h
}

/// Progress-only index updates have no hit snapshot. Keep the last complete
/// result set visible until a replacement snapshot (including an empty final one) arrives.
pub fn replace_file_hits(results: &mut Vec<Hit>, files: &[smooth_platform::files::Hit], refreshing: bool) {
    if refreshing && files.is_empty() {
        return;
    }
    results.retain(|h| !matches!(h.icon, IconRef::File(_)));
    results.extend(files.iter().map(file_hit));
}

/// Everything that can be answered at once. Files arrive later, from `file_hit`.
pub fn results(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if q.is_empty() {
        return vec![];
    }
    let mut v = vec![];
    if let Some(x) = calc::eval(q) {
        let s = calc::show(x);
        v.push(hit(&s, q, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000));
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    let timer = match words.as_slice() {
        [word, rest @ ..] if matches!(word.to_lowercase().as_str(), "timer" | "minutnik") => Some(rest),
        [hen, gio, rest @ ..] if hen.chars().map(search::fold).eq("hen".chars()) && gio.chars().map(search::fold).eq("gio".chars()) => Some(rest),
        _ => None,
    };
    if let Some(rest) = timer {
        if let Some(s) = quickadd::duration(&rest.join(" ")) {
            v.push(hit(&format!("{} {}", tr("Timer"), smooth_core::date::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990));
        }
    }
    if let Some((name, url)) = search::shortcut(q) {
        v.push(hit(&format!("{}: {}", name, words[1..].join(" ")), "", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 950));
    }
    for a in &st.apps {
        if let Some(s) = search::score(q, &a.name) {
            // Something already open or pinned is more likely to be meant.
            let known = st.tasks.iter().any(|t| t.id == a.id) as i32 * 25;
            v.push(app_hit(st, &a.id, s + known));
        }
    }
    let commands = [
        ("Settings", g::SETTINGS, Act::Goto(Page::System, 0)),
        ("Taskbar layout", g::APPS, Act::Goto(Page::Taskbar, 1)),
        ("System tray", g::BELL, Act::Goto(Page::TrayAlerts, 0)),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Hibernate", g::MOON, Act::Session(Session::Hibernate)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Task Manager", g::SPEED, Act::Url("taskmgr.exe".into())),
        ("Weather", g::SUN, Act::Open(What::Weather)),
    ];
    for (name, glyph, act) in commands {
        if name == "Weather" && st.weather.is_none() {
            continue;
        }
        // The Windows settings page has the exact name "Taskbar". Match it here as well
        // so the layout of the bar people are actually using comes first.
        let aliases: &[&str] = match &act {
            Act::Goto(Page::Taskbar, 1) => &[tr("Taskbar"), tr("Taskbar alignment"), tr("Center entire taskbar"), "center taskbar", "căn giữa Taskbar", "canh giữa Taskbar", "bố cục Taskbar"],
            Act::Goto(Page::System, 0) => &[tr("Language"), "Tiếng Việt", "English", "Polski"],
            _ => &[],
        };
        let score = [tr(name), name].into_iter().chain(aliases.iter().copied()).filter_map(|label| search::score(q, label)).max();
        if let Some(s) = score {
            v.push(hit(tr(name), smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s - 30));
        }
    }
    for p in PAGES {
        if !p.group.enabled(&st.cfg.search.settings) {
            continue;
        }
        let score = std::iter::once(tr(p.title)).chain(std::iter::once(p.title)).chain(p.aliases.split('|')).filter_map(|name| search::score(q, name)).max();
        if let Some(s) = score {
            v.push(hit(tr(p.title), tr("Windows settings"), IconRef::Glyph(p.icon), tr("Settings"), Act::Url(p.url.to_string()), s - 45));
        }
    }
    for w in &st.wins {
        if q.chars().count() >= 3 {
            if let Some(s) = search::score(q, &w.title).filter(|s| *s > 100) {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                v.push(hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), s - 70));
            }
        }
    }
    if let Some(u) = search::as_url(q) {
        v.push(hit(q, tr("Open in the browser"), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(u), 940));
    }
    let e = st.cfg.search.engine;
    v.push(hit(q, &format!("{} {}", tr("Search with"), e.name()), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(q)), 40));
    sort(&mut v);
    v
}
pub fn sort(v: &mut [Hit]) {
    v.sort_by(|a, b| b.score.cmp(&a.score).then(a.title.len().cmp(&b.title.len())));
}
/// File results have their own list. Apps/commands retain their original ranking.
pub fn indices(st: &State) -> Vec<usize> {
    st.results.iter().enumerate().filter(|(_, h)| matches!(h.icon, IconRef::File(_)) == st.search_files).map(|(i, _)| i).collect()
}
#[cfg(test)]
pub fn page(st: &State) -> Vec<usize> {
    indices(st).into_iter().skip(st.search_page * crate::views::start::ROWS).take(crate::views::start::ROWS).collect()
}
pub fn select_page(st: &mut State, page: usize) {
    let indices = indices(st);
    st.search_page = page.min(indices.len().saturating_sub(1) / crate::views::start::ROWS);
    st.selected = indices.get(st.search_page * crate::views::start::ROWS).copied().unwrap_or(usize::MAX);
}
/// Recompute search results after the app list changed, keeping file hits that arrived earlier.
pub fn refresh(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = results(st, query);
    if !v.is_empty() {
        v.extend(previous.iter().filter(|h| matches!(h.icon, IconRef::File(_))).cloned());
        sort(&mut v);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = ["Notepad", "Notion", "Steam", "Calculator"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert_eq!(first("how tall is the eiffel tower"), "how tall is the eiffel tower");
        assert!(results(&st, "  ").is_empty());
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = results(&st, "notep");
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(smooth_core::start::StartPins::from_bar(&["notepad".into()]));
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_))).all(|h| h.more.is_empty()));
    }
    #[test]
    fn an_app_can_be_found_and_removed() {
        let mut st = state();
        let what = |st: &State, id: &str| with_app(st, id).concat().iter().map(|m| m.1).collect::<Vec<_>>();
        let (at, off) = ("Open file location", "Uninstall…");
        assert!(![at, off].iter().any(|t| what(&st, "notepad").contains(t)));
        (st.apps[0].target, st.apps[0].remove) = (r"C:\Notes\n.exe".into(), Remove::Entry(Default::default()));
        assert!([at, off].iter().all(|t| what(&st, "notepad").contains(t)));
        // Nothing goes without a question.
        assert!(with_app(&st, "notepad")[2].iter().all(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == "notepad")));
        (st.apps[1].id, st.apps[1].place) = ("Notion_x!App".into(), r"C:\Apps\Notion".into());
        assert!([at, "App settings"].iter().all(|t| what(&st, "Notion_x!App").contains(t)));
        assert!(what(&st, r"D:\tool.exe").contains(&at));
    }
    /// Reads the sources, so that no text of the interface is forgotten.
    #[test]
    fn everything_has_a_translation() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for f in std::fs::read_dir(dir).unwrap().flatten() {
                if f.path().is_dir() {
                    walk(&f.path(), out);
                } else if f.path().extension().is_some_and(|e| e == "rs") {
                    let s = std::fs::read_to_string(f.path()).unwrap();
                    out.extend(s.split("tr(\"").skip(1).filter_map(|t| Some(t[..t.find("\")")?].to_string())));
                }
            }
        }
        let mut all: Vec<String> = PAGES.iter().map(|p| p.title.to_string()).collect();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn taskbar_settings_and_vietnamese_timer_are_searchable() {
        let st = state();
        for q in ["taskbar", "căn giữa", "canh giua taskbar", "bo cuc taskbar", "center taskbar"] {
            assert!(matches!(results(&st, q)[0].act, Act::Goto(Page::Taskbar, 1)), "{q}");
        }
        assert!(matches!(results(&st, "tieng viet")[0].act, Act::Goto(Page::System, 0)));
        for q in ["hẹn giờ 10 phút", "hen gio 10 phut", "timer 10", "minutnik 10"] {
            assert!(results(&st, q).iter().any(|h| matches!(h.act, Act::Timer(600))), "{q}");
        }
    }
    #[test]
    fn expanded_windows_settings_and_aliases_are_found() {
        let st = state();
        let first_url = |q: &str| {
            results(&st, q).into_iter().find_map(|h| match h.act {
                Act::Url(u) if u.starts_with("ms-settings:") || u.starts_with("windowsdefender:") => Some(u),
                _ => None,
            })
        };
        for (q, url) in [
            ("brightness", "ms-settings:display"),
            ("do sang", "ms-settings:display"),
            ("lock screen", "ms-settings:lockscreen"),
            ("man hinh khoa", "ms-settings:lockscreen"),
            ("firewall", "windowsdefender://firewall"),
            ("tuong lua", "windowsdefender://firewall"),
            ("game mode", "ms-settings:gaming-gamemode"),
            ("narrator", "ms-settings:easeofaccess-narrator"),
            ("vpn", "ms-settings:network-vpn"),
            ("ban phim", "ms-settings:typing"),
            ("cap nhat windows", "ms-settings:windowsupdate"),
        ] {
            assert_eq!(first_url(q).as_deref(), Some(url), "{q}");
        }
    }
    #[test]
    fn windows_settings_groups_can_be_switched_off() {
        let mut st = state();
        let found = |st: &State, q: &str, url: &str| results(st, q).iter().any(|h| matches!(&h.act, Act::Url(u) if u == url));
        assert!(found(&st, "game mode", "ms-settings:gaming-gamemode"));
        st.cfg.search.settings.gaming = false;
        assert!(!found(&st, "game mode", "ms-settings:gaming-gamemode"));
        assert!(found(&st, "display", "ms-settings:display"));
        st.cfg.search.settings.system = false;
        assert!(!found(&st, "display", "ms-settings:display"));
        st.cfg.search.settings = smooth_core::config::SettingsSearch {
            system: false,
            devices: false,
            network: false,
            personalization: false,
            apps: false,
            accounts: false,
            time: false,
            gaming: false,
            accessibility: false,
            privacy: false,
            update: false,
        };
        assert!(results(&st, "display").iter().all(|h| !matches!(&h.act, Act::Url(u) if u.starts_with("ms-settings:") || u.starts_with("windowsdefender:"))));
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(results(&state(), "zzzz").iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn file_results_never_replace_or_reorder_the_instant_app_list() {
        let mut st = state();
        st.results = results(&st, "notep");
        let before: Vec<_> = indices(&st).iter().map(|i| st.results[*i].title.clone()).collect();
        st.results.extend((0..30).map(|n| file_hit(&smooth_platform::files::Hit { name: format!("notepad-{n}.txt"), path: format!(r"C:\notepad-{n}.txt"), folder: false })));
        sort(&mut st.results);
        let after: Vec<_> = indices(&st).iter().map(|i| st.results[*i].title.clone()).collect();
        assert_eq!(before, after);
        assert!(matches!(st.results[page(&st)[0]].act, Act::Launch(_)));
        st.search_files = true;
        select_page(&mut st, 2);
        assert_eq!(page(&st).len(), crate::views::start::ROWS);
        assert_eq!(st.selected, page(&st)[0]);
        assert!(page(&st).iter().all(|i| matches!(st.results[*i].icon, IconRef::File(_))));
        select_page(&mut st, usize::MAX);
        assert_eq!(st.search_page, 4);
        assert_eq!(page(&st).len(), 2);
    }
    #[test]
    fn an_empty_file_tab_cannot_launch_the_app_selected_in_the_other_tab() {
        let mut st = state();
        st.results = results(&st, "notep");
        st.search_files = true;
        select_page(&mut st, 0);
        assert!(page(&st).is_empty());
        assert!(st.results.get(st.selected).is_none());
        st.search_files = false;
        select_page(&mut st, 0);
        assert!(matches!(st.results[st.selected].act, Act::Launch(_)));
    }
    #[test]
    fn search_uses_visible_ime_text_without_enter_or_a_commit() {
        let mut st = state();
        st.drafts.entry(Field::Search).or_default().set_preedit("notep", 5);
        assert_eq!(st.draft(Field::Search), "");
        let request = st.search_query();
        assert_eq!(request, "notep");
        assert_eq!(results(&st, &request)[0].title, "Notepad");
        // A snapshot for the visible composition must be accepted before it is committed.
        assert_eq!(st.search_query(), request);
        st.drafts.get_mut(&Field::Search).unwrap().commit_preedit("notep");
        assert_eq!(st.search_query(), request);
        st.drafts.get_mut(&Field::Search).unwrap().set_preedit("ad", 2);
        assert_eq!(st.search_query(), "notepad");
        assert_ne!(st.search_query(), request);
    }
    #[test]
    fn search_query_tracks_vietnamese_preedit_replacement_and_cancellation() {
        let mut st = state();
        let mut text = smooth_core::edit::TextBox::new("  bản cũ  ");
        text.select_all();
        text.set_preedit("  hóa đơn  ", 8);
        st.drafts.insert(Field::Search, text);
        assert_eq!(st.search_query(), "hóa đơn");
        st.drafts.get_mut(&Field::Search).unwrap().set_preedit("  hóa đơn mới  ", 12);
        assert_eq!(st.search_query(), "hóa đơn mới");
        st.drafts.get_mut(&Field::Search).unwrap().end_preedit();
        assert_eq!(st.search_query(), "");
    }
    #[test]
    fn refresh_drops_uninstalled_apps_and_keeps_files() {
        let mut st = state();
        let mut prev = results(&st, "notep");
        prev.push(file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false }));
        st.apps.retain(|a| a.id != "notepad");
        let after = refresh(&st, "notep", &prev);
        assert!(!after.iter().any(|h| matches!(&h.act, Act::Launch(id) if id == "notepad")));
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
    }

    #[test]
    fn file_progress_does_not_clear_the_last_snapshot_but_final_empty_does() {
        let file = smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false };
        let mut hits = vec![file_hit(&file)];

        replace_file_hits(&mut hits, &[], true);
        assert!(hits.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));

        replace_file_hits(&mut hits, &[], false);
        assert!(hits.iter().all(|h| !matches!(h.icon, IconRef::File(_))));
    }
}
