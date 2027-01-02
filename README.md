<p align="center"><img src="docs/images/banner.webp" width="100%" alt="Smooth Plus floating glass dock"></p>
<h1 align="center">Smooth Plus by Zn1ght</h1>
<p align="center">A native Windows 11 shell with a floating glass dock, adaptive Home activity and live music controls.</p>

![Smooth Plus in Vietnamese: dark theme, music player, lunar calendar, Quick settings, Start and the divided dock](docs/images/dark.jpg)

*Sample views rendered by Smooth Plus with fictional data. No personal desktop, messages or account information is shown.*

*Ảnh dựng từ Smooth Plus bằng dữ liệu mẫu, không dùng màn hình, tin nhắn hay thông tin tài khoản cá nhân.*

Smooth Plus takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **Current release: 1.0.130** ([download](https://github.com/Z-n1ght/smooth-plus/releases/latest)) for Windows 11 x64.
> It runs natively and is careful with your taskbar. `smooth.exe --try` starts it beside the normal taskbar and changes nothing.

## Smooth Plus by Zn1ght (English first)

Smooth Plus by **Zn1ght** is a community modification of [Smooth by fursonek](https://github.com/fursonek/smooth). It keeps the original project’s native Windows shell approach and extends it with additional Taskbar layout, Home, appearance, widget, tray, browser-profile, folder, preset, context-rule and MSI installation controls.

### What's new in 1.0.130

- The music widget cycles repeat off → one → all → off and marks active repeat modes with `1` or `ALL`.

### What's new in 1.0.129

- Clicking the dock's Network icon now opens Wi-Fi networks directly, skipping the Quick Settings overview.

### What's new in 1.0.128

- Fix Quick Settings slider dragging: adjusting a slider no longer gets mistaken for reordering the controls. Drag to another equal-sized slider to change their order.

### What's new in 1.0.127

- Quick Settings now has individual show/hide switches for the Network, Bluetooth, Sound and Power cards, plus the Brightness and Volume sliders. Visible controls keep their order, and each choice is saved.
- Long song titles scroll slowly to the left and loop in the compact music player; this follows *Settings → Appearance → Motion → Scroll long titles*.

### What's new in 1.0.126

- The dock shows a count for unread Zalo notifications; the red badge has white text, no dark outline and stays within the app icon.
- The music waveform keeps the track colour for the played portion and uses white for the part not yet played.
- Fresh installs now start with portable dock and tray preferences, without personal pins, accounts, paths or device lists.
- Home hover now responds correctly at the extended Show desktop corner.

### What's new in 1.0.125

- Settings → Shortcuts now lists <kbd>Ctrl</kbd>+<kbd>Space</kbd> for play/pause; it works when a track is available and no text field has focus.
- Volume feedback from scrolling over the docked music widget or sound button now follows the selected *Short alerts* destination.
- Choose System tray or Center for a popup there, or Dynamic Home to keep volume feedback beside Home.
- The dock clock shows seconds by default, including after upgrading an older settings file. You can turn them off under *Settings → System tray → Show seconds*.

![Docked music widget beside Home, with sample album art and waveform](docs/images/media-dock.png)

**Features in this fork:**
- **Music:** album art and a live waveform dock beside Home; click the cover to play or pause, click the widget body for details, use <kbd>Ctrl</kbd>+<kbd>Space</kbd> to toggle playback, and scroll over the widget to change volume.
- **Dock:** the status box and hidden-icons button are merged into one dock, with Home and Task Manager buttons; every icon can be dragged between the dock and the hidden-icons panel. New defaults: divided dark dock, Home activity, hidden optional widgets and the network button hidden.
- **Auto-hide:** the dock rises when the pointer touches the bottom edge over a maximised window or a movie, gives the edge to full-screen games, and retracts as soon as the pointer moves into another window near the edge — so it no longer sits over text boxes such as Zalo’s message box.
- **Search on the dock:** a search box right of Start; type directly into it, toggle it on or off in *Settings → Taskbar*. Typing with the Windows Vietnamese Telex IME works inline with live app suggestions; results are centred over the dock.
- **Start menu:** opens starting from the left edge of the dock instead of spilling to the left; All apps keeps the 3 most recently installed and 3 most recently opened apps at the top.
- **Vietnamese:** Vietnamese lunar calendar in the calendar panel (lunar day under each solar day, `1/11` on the first day, `N` for a leap month), Vietnamese Telex IME search, and full Vietnamese interface.
- **Window previews:** pointing at a window thumbnail switches to that window immediately; moving across the previews switches between the windows of an app while the cards stay in fixed positions.
- **Drag and drop:** drag files or images from a folder onto an app button on the dock and wait a moment — its window comes forward so you can drop them into the app; dropping directly on the button also opens the files with that app and keeps them in the stash.
- **Status box:** pointing at a button nudges only that button up, and pressing it no longer sinks the whole cluster.
- **Tools:** a screenshot button right of the notification bell (presses Caps Lock Ctrl Alt S; falls back to Windows Snipping Tool when Zalo is not running), the dock clock shows seconds by default (toggle under *Settings → System tray → Show seconds*), hold-and-drag the volume button on the dock to change volume, and an in-app updater in Quick settings (GitHub Releases of this repository or your own HTTPS manifest with SHA-256).
- **Shortcuts fixed:** Ctrl+Esc opens Start, Ctrl+Space toggles available music, Win+Ctrl+V opens the sound page, and releasing Win after another modifier does not open Start by mistake.

**Author and maintainer:** Zn1ght
**Repository:** [github.com/Z-n1ght/smooth-plus](https://github.com/Z-n1ght/smooth-plus)
**Upstream source:** [github.com/fursonek/smooth](https://github.com/fursonek/smooth)
**Modified project:** Smooth Plus by Zn1ght, released under the applicable terms of the upstream GPL-3.0 project.

### Tiếng Việt

Smooth Plus by **Zn1ght** là bản mod cộng đồng dựa trên [Smooth của fursonek](https://github.com/fursonek/smooth). Dự án giữ hướng tiếp cận native Windows của bản gốc và mở rộng các tùy chọn Taskbar, Home, giao diện, widget, system tray, profile trình duyệt, folder icon, preset, context rule và cài đặt MSI.

#### Điểm mới trong 1.0.130

- Widget nhạc có thể chuyển giữa tắt lặp, lặp tất cả và lặp một bài nếu trình phát hiện tại hỗ trợ điều khiển lặp.

#### Điểm mới trong 1.0.129

- Bấm icon Mạng trên dock giờ mở thẳng danh sách Wi‑Fi, bỏ qua trang tổng quan Cài đặt nhanh.

#### Điểm mới trong 1.0.128

- Sửa thao tác kéo thanh trượt trong Cài đặt nhanh: kéo để chỉnh không còn bị nhầm thành đổi thứ tự. Kéo sang thanh trượt khác cùng kích thước để sắp xếp lại.

#### Điểm mới trong 1.0.127

- Cài đặt nhanh có công tắc ẩn/hiện riêng cho các thẻ Mạng, Bluetooth, Âm thanh, Nguồn điện và thanh trượt Độ sáng, Âm lượng. Các mục đang hiện giữ nguyên thứ tự và từng lựa chọn được lưu lại.
- Tên bài hát dài chạy từ phải sang trái rồi lặp lại trong trình phát nhạc gọn; tính năng theo *Cài đặt → Giao diện → Chuyển động → Cuộn tiêu đề dài*.

#### Điểm mới trong 1.0.126

- Dock hiện số thông báo Zalo chưa đọc; badge đỏ có chữ trắng, không viền tối và nằm gọn trong icon ứng dụng.
- Waveform nhạc giữ màu bài hát cho phần đã phát và dùng màu trắng cho phần chưa phát tới.
- Cài đặt mới dùng các tùy chỉnh dock và khay hệ thống an toàn, không lấy icon ghim, tài khoản, đường dẫn hay danh sách thiết bị cá nhân.
- Nút Home nhận rê chuột đúng ở vùng mở rộng của góc Hiện màn hình nền.

#### Điểm mới trong 1.0.125

- Cài đặt → Phím tắt giờ liệt kê <kbd>Ctrl</kbd>+<kbd>Space</kbd> để phát/tạm dừng nhạc; phím hoạt động khi có bài và không có ô nhập liệu đang focus.
- Phản hồi âm lượng khi cuộn widget nhạc hoặc nút âm thanh trên dock giờ theo vị trí *Thông báo ngắn* đã chọn.
- Chọn Khay hệ thống hoặc Giữa để hiện popup tại đó, hoặc Home động để hiện âm lượng cạnh Home.
- Đồng hồ dock mặc định hiện giây, kể cả khi nâng cấp từ file cấu hình cũ. Có thể tắt trong *Cài đặt → System tray → Hiện giây*.

![Widget nhạc gắn cạnh Home, có ảnh bìa và waveform mẫu](docs/images/media-dock.png)

**Các tính năng của bản mod:**
- **Âm nhạc:** ảnh bìa và waveform trực tiếp nằm cạnh Home; bấm ảnh bìa để phát/tạm dừng, bấm phần widget còn lại để xem chi tiết, dùng <kbd>Ctrl</kbd>+<kbd>Space</kbd> để bật/tắt nhạc và cuộn trên widget để chỉnh âm lượng.
- **Dock:** gộp hộp trạng thái và nút icon ẩn thành một dock, thêm nút Home và Task Manager; mọi icon kéo thả được giữa dock và bảng icon ẩn. Mặc định mới: dock chia ô nền tối, Home hiển thị hoạt động, ẩn bớt widget và ẩn nút network.
- **Tự ẩn thông minh:** dock trồi lên khi con trỏ chạm mép dưới lúc xem phim hoặc cửa sổ maximize, nhường mép cho game full-screen, và tự thu lại ngay khi con trỏ rời dock vào cửa sổ khác ở gần mép dưới — không còn nằm che ô soạn tin nhắn Zalo hay các ô nhập liệu.
- **Tìm kiếm trên dock:** ô tìm kiếm ngay bên phải Start, gõ trực tiếp vào đó và bật/tắt trong *Cài đặt → Taskbar*. Gõ tiếng Việt bằng bộ gõ Telex (IME) hiện chữ đang ghép và gợi ý app ngay; kết quả căn giữa trên dock.
- **Menu Start:** bắt đầu từ mép trái của dock thay vì lệch sang trái; All apps giữ 3 app mới cài và 3 app mới mở ở đầu danh sách.
- **Tiếng Việt:** lịch âm Việt Nam trong bảng lịch (ngày âm dưới ngày dương, mùng 1 hiện `1/11`, tháng nhuận có `N`), tìm kiếm bằng Telex IME và giao diện tiếng Việt đầy đủ.
- **Ảnh xem trước cửa sổ:** rê chuột vào ảnh xem trước của cửa sổ nào là chuyển ngay sang cửa sổ đó; di chuột qua lại giữa các cửa sổ của cùng app mà các ảnh vẫn cố định vị trí.
- **Kéo thả tệp:** kéo tệp hoặc ảnh từ thư mục vào nút app trên dock rồi giữ khoảng 0,25 giây — cửa sổ app tự hiện lên trước để thả tệp vào; thả thẳng lên nút app cũng mở tệp bằng app đó và vẫn lưu vào stash.
- **Cụm trạng thái:** rê chuột tới icon nào chỉ icon đó nhích lên, bấm vào không còn làm lún cả cụm.
- **Tiện ích:** nút chụp màn hình bên phải chuông thông báo (gửi Caps Lock Ctrl Alt S; nếu Zalo không chạy sẽ dùng Snipping Tool của Windows), đồng hồ ở dock mặc định hiện giây (bật/tắt trong *Cài đặt → System tray → Hiện giây*), giữ và kéo nút âm lượng trên dock để chỉnh âm lượng, nút cập nhật trong Quick settings (lấy từ GitHub Releases của kho này hoặc manifest HTTPS riêng kèm SHA-256).
- **Sửa phím tắt:** Ctrl+Esc mở Start, Win+Ctrl+V mở trang âm thanh, nhả phím Win sau phím khác không còn mở nhầm Start.

**Tác giả và maintainer:** Zn1ght
**Kho mã nguồn:** [github.com/Z-n1ght/smooth-plus](https://github.com/Z-n1ght/smooth-plus)
**Nguồn upstream:** [github.com/fursonek/smooth](https://github.com/fursonek/smooth)
**Tên dự án hiện tại:** Smooth Plus by Zn1ght.

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, a program that wants
you turns amber. It appears on every screen, at the bottom or at the top, with the system tray on the right. It can hide by
itself, always or only while a window reaches it: touch the edge of the screen and it comes out from under the pointer,
spreading to both sides. When hidden, it retracts again as soon as the pointer moves back into another window near the edge,
so it never stays over a message box or text field.

**The divided dock** (the default) merges the status box, clock, hidden-icons arrow, pinned notification icons, Home, Task
Manager and the screenshot button into one glass box. Drag any icon between the status box and the hidden-icons panel, or
drag the volume button sideways to change the volume. Pointing at a button nudges only that button up; pressing it gives
way on its own instead of sinking the whole box.

**Window previews.** Hovering an app on the dock shows live thumbnails of its visible windows and saved pictures of minimized
windows, with a close button on each. A minimized app's icon cannot cover its saved picture. If no snapshot has been saved yet,
open the window once so Smooth Plus can capture it. Point at
a thumbnail to switch straight to that window; moving across the previews switches between the windows while the cards stay
in the same places. Drag a preview to move the window there (also to another screen); <kbd>Esc</kbd> puts it back. Hovering
a player's preview also shows previous, play/pause and next controls when Smooth Plus can match the app to a single media
session. Turn off *Settings → Home panel → Music* to hide these controls.

**Drag and drop.** Drag files onto the pill to keep them in the stash. Drag files or images from a folder onto an app button
on the dock and rest there for a moment: the app's window comes forward, ready to receive the drop (for example, drag an
image onto Zalo's button, then drop it into Zalo). Dropping directly on the button also opens the files with that app and
keeps them in the stash.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later. The screenshot
button right of the notification bell presses <kbd>Caps Lock</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> (Zalo's capture
shortcut); when Zalo is not running it opens the Windows Snipping Tool instead.

![Smooth Plus clipboard panel and screenshot preview with fictional sample data](docs/images/clipboard.jpg)

**Search on the dock.** The search box right of Start is typed into directly and can be switched on or off under
*Settings → Taskbar → Search box on the taskbar*. Suggestions appear as you type, including while the Windows Vietnamese
Telex input method is still composing; results open centred over the dock. When the search box is focused, the search
results replace the Start menu.

**Start and search** open with the Windows key: apps, Steam games, more than 100 Windows Settings pages, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. Each Windows Settings group can be switched on or off under
*Settings → Start and search → Windows settings*. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it. The Start menu begins at the left edge of the dock, and *All apps* keeps the 3 most recently
installed and 3 most recently opened apps at the top.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker and night light. Click the network, volume or battery icon to open it. Right-click an icon for its
own menu. Scroll over the status area to change the volume or middle-click the speaker to toggle mute. The update button
in Quick settings checks this repository's GitHub Releases (or your own HTTPS manifest with SHA-256), shows what is new and
installs a new version with a rollback guard; the three-dot button collapses Quick settings back to the bar.

![Smooth Plus in Vietnamese: light theme, music player, weather, Quick settings, Start and the divided dock](docs/images/light.jpg)

Colours follow the wallpaper. There are dark and light themes, English, Polish and Vietnamese, keyboard control everywhere, names
and values for screen readers, and no movement when Windows is told to show no animations.

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start |
| <kbd>Ctrl</kbd>+<kbd>Space</kbd> | toggle available music when no text input is focused |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | sound page in Quick settings |
| <kbd>Caps Lock</kbd>+<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | the screenshot button's shortcut (Zalo capture, or Windows Snipping Tool when Zalo is not running) |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus background apps. Use arrows to choose an icon, <kbd>Enter</kbd> to activate it, <kbd>Shift</kbd>+<kbd>F10</kbd> for its menu and <kbd>Esc</kbd> to close |
| <kbd>Win</kbd>+<kbd>N</kbd> | calendar, agenda and notifications |
| <kbd>Win</kbd>+<kbd>Space</kbd> | switch keyboard layouts in Windows |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Taskbar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

**Arrange the taskbar.** Right-click CPU or Disk and choose *Taskbar layout*, or search for `taskbar` in Start.
Align the row to the left, centre or right.
*Whole row* centres everything together. *Start + apps* centres the app buttons when space permits.
If one side runs out of room, use *Balance sides* to move the app group between tiles while keeping the other tiles in order.
Choose *Right edge* to keep the system tray and clock on the right.

Drag a tile on the bar, or use *Move left* and *Move right* in its menu. In *Settings → Taskbar*, drag a row, select
a row and then its destination, or use the arrows. Press <kbd>Esc</kbd> to cancel. The same page lets you lock dragging
on the bar, adjust spacing, switch to compact readings and bring back hidden widgets.

To use Vietnamese, select *Settings → General → Language → Tiếng Việt*. Search understands Vietnamese with or without
accents, and the Windows Vietnamese Telex input method works inline in the search fields.

*Settings → Taskbar* has a switch for the **Search box on the taskbar** (the search box right of Start) so you can turn it
on or off at will; on narrow screens it hides itself to leave room for apps. The same page sets Taskbar alignment, auto-hide,
Home tile, tile order, spacing, floating panels and multi-screen behaviour.

Turn on *Settings → Taskbar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Taskbar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

**System tray.** Click the arrow to see hidden icons. Drag icons between this panel and the bar to pin or unpin them.
Drag within either area to change their order. On narrow monitors extra pins move into the panel until there is room again.
*Settings → System tray* controls the position, grid size, status buttons, privacy indicators and clock.
The language indicator follows the focused window. Select it to pick a keyboard layout. During initial setup Smooth Plus
pins a running EVKey or UniKey switch if the tray has no pins yet.

The dock clock shows hours, minutes and seconds by default (switch seconds off under *Settings → System tray → Show seconds*).
Click the clock or bell to see the month, agenda and notifications. The calendar includes the Vietnamese lunar calendar:
the lunar day sits under each solar day, the first day of a lunar month shows `1/11` and a leap month is marked `N`.
The moon button quiets Smooth Plus alerts. Right-click the clock for the Windows notification centre. Select the far right corner
to show or restore the desktop.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth Plus quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth Plus again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth.exe --restore`.

## Getting it

Download the latest release from [github.com/Z-n1ght/smooth-plus/releases](https://github.com/Z-n1ght/smooth-plus/releases):

- `Smooth-Plus-<version>-x64.msi` — the installer for Windows 11 x64. It installs for the current user in
  `%LOCALAPPDATA%\Programs\Smooth Plus`. Open **Smooth Plus** from Start. The package is unsigned and Windows may show a
  warning on first use.
- `smooth.exe` — the standalone program. Put it in any folder you like and run it; the in-app updater can replace it with a
  newer release from this repository (or your own HTTPS manifest with SHA-256). Quit Smooth Plus from its bar menu before
  installing a newer MSI.

Updates are also available inside the app: open **Quick settings → New version** (the circular-arrow button) to read
what changed and install it, or press **Update now** in *Settings → About* to fetch the latest GitHub release, verify it,
install it and reopen Smooth Plus directly, with a rollback guard.
Turn automatic checks off under *Settings → About → Look for new versions*. Use
*Settings → Apps → Installed apps → Smooth Plus* to remove the MSI version. Settings, to-dos, events and the clipboard
stash live in `%LOCALAPPDATA%\Smooth Plus` and survive upgrades and removal.

To build the installer locally, use [Rust](https://rustup.rs) with the x64 MSVC toolchain, the Visual Studio C++ build
tools and the .NET 10 SDK. In PowerShell at the repository root run

```powershell
.\build-msi.ps1
```

The script restores the WiX SDK, builds the release binary, checks its version and writes the MSI to `out\`.
To try the installed program beside the Windows taskbar, run the following in PowerShell.

```powershell
& "$env:LOCALAPPDATA\Programs\Smooth Plus\smooth.exe" --try
```

## What's new in each release

Every release has its changes in [CHANGELOG.md](CHANGELOG.md), and the same notes are shown inside the app before it
updates.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | about 5.3 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. The MSI build uses Windows Installer for upgrades. Standalone builds can check GitHub
for new versions a few times a day. Turn that off under *Settings → About*. GitHub receives an address and the name of the
program. Other network features depend on what you enable.

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/Z-n1ght/smooth-plus/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, and stay there. The clipboard list, pictures included, is
a folder on your computer and nothing else. It can be switched off, and leaves out what password managers mark as private. AI plan limits come from files T3 Code and Codex keep on your computer and from the
status line of Claude Code, which you can connect in the settings; Smooth Plus never signs in anywhere for them. The pictures of
people in notifications come from the list of notifications Windows keeps.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light toggles Windows' current filter directly without changing its schedule or strength. Unsupported Windows state formats report an error instead of modifying them. Casting opens the Windows page.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Smooth Plus by Zn1ght is a community modification of [Smooth by fursonek](https://github.com/fursonek/smooth).
It is an independent project, not affiliated with or endorsed by
Microsoft. Windows is a trademark of Microsoft.
