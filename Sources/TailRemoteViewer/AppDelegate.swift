import AppKit
import ApplicationServices

final class AppDelegate: NSObject, NSApplicationDelegate {
    private var viewer: ViewerController?
    private var accessibilityItem: NSMenuItem?
    private var healthTimer: Timer?
    private var lastHealthTick = ProcessInfo.processInfo.systemUptime
    private var signalSources: [DispatchSourceSignal] = []
    private var permissionGateWorkItem: DispatchWorkItem?
    /// The sheet that stands in the way until Accessibility is granted.
    private var permissionAlert: NSAlert?
    /// The first connection (or the connect prompt) has been started.
    private var startedConnecting = false

    func applicationDidFinishLaunching(_ notification: Notification) {
        Log.start()
        let info = Bundle.main.infoDictionary
        Log.write("launch \(info?["CFBundleShortVersionString"] ?? "?") (\(info?["CFBundleVersion"] ?? "?")) macOS \(ProcessInfo.processInfo.operatingSystemVersionString) path=\(Bundle.main.bundlePath) accessibility=\(AXIsProcessTrusted())")
        Log.write(
            "language startup: selected=\(AppLanguage.current) saved=\(UserDefaults.standard.string(forKey: "appLanguage") ?? "none") " +
            "AppleLanguages=\(UserDefaults.standard.array(forKey: "AppleLanguages") ?? []) localePreferred=\(Locale.preferredLanguages)"
        )
        let capture = KeyCapture.shared
        capture.restoreLeftovers()
        CrashGuard.install()
        installTerminationSignalHandlers()
        buildMenu()

        let viewer = ViewerController()
        self.viewer = viewer
        viewer.onLanguageChange = { [weak self] code in
            self?.applyLanguage(code)
        }
        capture.onForward = { [weak viewer] script in viewer?.evaluate(script) }
        capture.onNativePaste = { [weak viewer] in viewer?.pasteFromLocalClipboard() }
        capture.onRelease = { NSApp.hide(nil) }
        capture.onStateChange = { [weak self] in self?.refreshCaptureUI() }

        let center = NotificationCenter.default
        center.addObserver(self, selector: #selector(appDidBecomeActive(_:)),
                           name: NSApplication.didBecomeActiveNotification, object: nil)
        center.addObserver(self, selector: #selector(appDidResignActive(_:)),
                           name: NSApplication.didResignActiveNotification, object: nil)

        _ = capture.installTapIfPossible(prompt: false)
        capture.installLocalMonitor()
        healthTimer = Timer.scheduledTimer(timeInterval: 1.0, target: self, selector: #selector(healthTick(_:)),
                                           userInfo: nil, repeats: true)

        viewer.showWindow()
        NSApp.activate(ignoringOtherApps: true)
        capture.setAppActive(NSApp.isActive)
        refreshCaptureUI()

        beginWhenPermitted()
    }

    // MARK: - Permission gate

    /// Connects only once the keyboard can be captured. Without Accessibility every key
    /// would be handled by this Mac, which is what the app exists to prevent, so it does
    /// not connect at all until then.
    private func beginWhenPermitted() {
        guard !startedConnecting else { return }
        guard KeyCapture.shared.tapInstalled else {
            if !KeyCapture.shared.accessibilityTrusted {
                schedulePermissionGate()
            }
            return
        }
        startedConnecting = true
        Log.write("keyboard capture available, connecting")
        if let url = launchURL() {
            viewer?.load(url)
        }
    }

    private func schedulePermissionGate() {
        guard permissionGateWorkItem == nil else { return }
        Log.write("permission gate deferred while Accessibility status settles")
        let workItem = DispatchWorkItem { [weak self] in
            guard let self else { return }
            self.permissionGateWorkItem = nil
            let capture = KeyCapture.shared
            guard !self.startedConnecting, !capture.tapInstalled, !capture.accessibilityTrusted else {
                return
            }
            self.showPermissionGate()
        }
        permissionGateWorkItem = workItem
        DispatchQueue.main.asyncAfter(deadline: .now() + 3, execute: workItem)
    }

    private func showPermissionGate() {
        let capture = KeyCapture.shared
        guard permissionAlert == nil, !capture.tapInstalled, !capture.accessibilityTrusted,
              let window = viewer?.window else { return }
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = L10n.permissionTitle
        alert.informativeText = L10n.permissionMessage
        alert.addButton(withTitle: L10n.openSystemSettings)
        alert.addButton(withTitle: L10n.quit)
        permissionAlert = alert
        Log.write("permission gate shown: not connecting without Accessibility")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self else { return }
            self.permissionAlert = nil
            if KeyCapture.shared.tapInstalled {
                // Granted meanwhile: the health timer closed the sheet.
                self.beginWhenPermitted()
            } else if KeyCapture.shared.accessibilityTrusted {
                Log.write("accessibility granted but keyboard event tap is unavailable")
                self.refreshCaptureUI()
            } else if response == .alertFirstButtonReturn {
                self.openAccessibilitySettings(nil)
                // Stay in the way while the user is in System Settings.
                DispatchQueue.main.async { self.beginWhenPermitted() }
            } else {
                NSApp.terminate(nil)
            }
        }
    }

    private func dismissPermissionGate() {
        guard let sheet = permissionAlert?.window, let parent = sheet.sheetParent else { return }
        parent.endSheet(sheet)
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    func applicationWillTerminate(_ notification: Notification) {
        KeyCapture.shared.shutdown()
        Log.flush()
    }

    // MARK: - Activation & health

    @objc private func appDidBecomeActive(_ notification: Notification) {
        KeyCapture.shared.setAppActive(true)
    }

    @objc private func appDidResignActive(_ notification: Notification) {
        KeyCapture.shared.setAppActive(false)
    }

    @objc private func healthTick(_ timer: Timer) {
        let capture = KeyCapture.shared
        let now = ProcessInfo.processInfo.systemUptime
        if now - lastHealthTick > 2.5 {
            Log.write("main timer gapMs=\(Int((now - lastHealthTick) * 1000)) active=\(NSApp.isActive)")
        }
        lastHealthTick = now
        if !capture.tapInstalled {
            _ = capture.installTapIfPossible(prompt: false)
        }
        capture.checkHealth()
        if !startedConnecting && capture.tapInstalled {
            if permissionAlert != nil {
                dismissPermissionGate() // its completion handler connects
            } else {
                beginWhenPermitted()
            }
        } else if !capture.tapInstalled && capture.accessibilityTrusted {
            if permissionAlert != nil {
                dismissPermissionGate()
            }
            refreshCaptureUI()
        }
    }

    @objc private func openAccessibilitySettings(_ sender: Any?) {
        _ = KeyCapture.shared.installTapIfPossible(prompt: true)
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            _ = NSWorkspace.shared.open(url)
        }
    }

    private func refreshCaptureUI() {
        let capture = KeyCapture.shared
        accessibilityItem?.isHidden = capture.tapInstalled
        viewer?.showCaptureState(capture.status)
    }

    // MARK: - Menu actions (keyboard shortcuts only work while capture is not armed)

    @objc private func connect(_ sender: Any?) {
        guard KeyCapture.shared.tapInstalled else { showPermissionGate(); return }
        viewer?.promptConnect()
    }

    @objc private func reload(_ sender: Any?) {
        guard KeyCapture.shared.tapInstalled else { showPermissionGate(); return }
        viewer?.reload()
    }

    @objc private func disconnect(_ sender: Any?) {
        viewer?.disconnect()
    }

    @objc private func refreshVideo(_ sender: Any?) {
        Log.write("manual video refresh requested")
        viewer?.evaluate("window.dispatchEvent(new Event('trv-refresh-video'))")
    }

    // MARK: - Setup

    private func launchURL() -> URL? {
        var args = Array(CommandLine.arguments.dropFirst())
        while let arg = args.first {
            args.removeFirst()
            if arg.hasPrefix("-") {
                if let next = args.first, !next.hasPrefix("-") { args.removeFirst() }
                continue
            }
            if let url = ViewerController.normalize(arg) { return url }
        }
        return nil
    }

    private func installTerminationSignalHandlers() {
        for sig in [SIGTERM, SIGINT, SIGHUP] {
            signal(sig, SIG_IGN)
            let source = DispatchSource.makeSignalSource(signal: sig, queue: .main)
            source.setEventHandler {
                KeyCapture.shared.shutdown()
                Log.flush()
                exit(0)
            }
            source.resume()
            signalSources.append(source)
        }
    }

    @objc private func selectLanguage(_ sender: NSMenuItem) {
        guard let code = sender.representedObject as? String else { return }
        applyLanguage(code)
    }

    private func applyLanguage(_ code: String) {
        AppLanguage.set(code)
        buildMenu()
        refreshCaptureUI()
        viewer?.refreshLauncherLanguage()
    }

    private func buildMenu() {
        let mainMenu = NSMenu()

        let appMenu = NSMenu(title: "TailRemote Viewer")
        appMenu.addItem(withTitle: L10n.aboutApp,
                        action: #selector(NSApplication.orderFrontStandardAboutPanel(_:)), keyEquivalent: "")
        appMenu.addItem(.separator())
        let chordInfo = NSMenuItem(title: L10n.returnToMac(KeyCapture.releaseChordLabel), action: nil, keyEquivalent: "")
        chordInfo.isEnabled = false
        appMenu.addItem(chordInfo)
        let accessibility = NSMenuItem(title: L10n.grantAccessibility,
                                       action: #selector(openAccessibilitySettings(_:)), keyEquivalent: "")
        accessibility.target = self
        appMenu.addItem(accessibility)
        accessibilityItem = accessibility
        appMenu.addItem(.separator())
        appMenu.addItem(withTitle: L10n.hideApp, action: #selector(NSApplication.hide(_:)), keyEquivalent: "h")
        appMenu.addItem(.separator())
        appMenu.addItem(withTitle: L10n.quitApp, action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        addSubmenu(appMenu, to: mainMenu)

        let connectionMenu = NSMenu(title: L10n.menuConnection)
        let connectItem = NSMenuItem(title: L10n.connectToHostMenu, action: #selector(connect(_:)), keyEquivalent: "o")
        connectItem.keyEquivalentModifierMask = [.command, .shift]
        connectItem.target = self
        connectionMenu.addItem(connectItem)
        connectionMenu.addItem(withTitle: L10n.disconnectMenu,
                               action: #selector(disconnect(_:)), keyEquivalent: "").target = self
        let reloadItem = NSMenuItem(title: L10n.reload, action: #selector(reload(_:)), keyEquivalent: "r")
        reloadItem.keyEquivalentModifierMask = [.command, .shift]
        reloadItem.target = self
        connectionMenu.addItem(reloadItem)
        addSubmenu(connectionMenu, to: mainMenu)

        // Needed for typing in local dialogs (connect sheet) and the page's own forms.
        let editMenu = NSMenu(title: L10n.menuEdit)
        editMenu.addItem(withTitle: L10n.undo, action: Selector(("undo:")), keyEquivalent: "z")
        editMenu.addItem(withTitle: L10n.redo, action: Selector(("redo:")), keyEquivalent: "Z")
        editMenu.addItem(.separator())
        editMenu.addItem(withTitle: L10n.cut, action: #selector(NSText.cut(_:)), keyEquivalent: "x")
        editMenu.addItem(withTitle: L10n.copy, action: #selector(NSText.copy(_:)), keyEquivalent: "c")
        editMenu.addItem(withTitle: L10n.paste, action: #selector(NSText.paste(_:)), keyEquivalent: "v")
        editMenu.addItem(withTitle: L10n.selectAll, action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
        addSubmenu(editMenu, to: mainMenu)

        let viewMenu = NSMenu(title: L10n.menuView)
        viewMenu.addItem(withTitle: L10n.refreshVideo, action: #selector(refreshVideo(_:)), keyEquivalent: "").target = self
        let fullScreen = NSMenuItem(title: L10n.fullScreen, action: #selector(NSWindow.toggleFullScreen(_:)), keyEquivalent: "f")
        fullScreen.keyEquivalentModifierMask = [.command, .control]
        viewMenu.addItem(fullScreen)
        addSubmenu(viewMenu, to: mainMenu)

        let languageMenu = NSMenu(title: L10n.menuLanguage)
        let systemLanguage = NSMenuItem(title: L10n.systemDefaultLanguage,
                                        action: #selector(selectLanguage(_:)), keyEquivalent: "")
        systemLanguage.target = self
        systemLanguage.representedObject = AppLanguage.systemCode
        systemLanguage.state = AppLanguage.savedLanguage == nil ? .on : .off
        languageMenu.addItem(systemLanguage)
        languageMenu.addItem(.separator())
        for option in AppLanguage.available {
            let item = NSMenuItem(title: option.name, action: #selector(selectLanguage(_:)), keyEquivalent: "")
            item.target = self
            item.representedObject = option.code
            item.state = AppLanguage.savedLanguage.map { $0 == option.code } == true ? .on : .off
            languageMenu.addItem(item)
        }
        addSubmenu(languageMenu, to: mainMenu)

        let windowMenu = NSMenu(title: L10n.menuWindow)
        windowMenu.addItem(withTitle: L10n.minimize, action: #selector(NSWindow.performMiniaturize(_:)), keyEquivalent: "m")
        addSubmenu(windowMenu, to: mainMenu)
        NSApp.windowsMenu = windowMenu

        NSApp.mainMenu = mainMenu
    }

    private func addSubmenu(_ submenu: NSMenu, to menu: NSMenu) {
        let item = NSMenuItem(title: submenu.title, action: nil, keyEquivalent: "")
        item.submenu = submenu
        menu.addItem(item)
    }
}

enum RecentHosts {
    private static let key = "recentHosts"

    static var list: [String] {
        UserDefaults.standard.stringArray(forKey: key) ?? []
    }

    /// Stores only the origin, so a Direct Network `?token=` secret is never written to disk.
    static func add(_ url: URL) {
        guard var components = URLComponents(url: url, resolvingAgainstBaseURL: false) else { return }
        components.path = "/"
        components.query = nil
        components.fragment = nil
        components.user = nil
        components.password = nil
        guard let origin = components.url?.absoluteString else { return }
        var hosts = list.filter { $0 != origin }
        hosts.insert(origin, at: 0)
        UserDefaults.standard.set(Array(hosts.prefix(8)), forKey: key)
    }

    static func remove(_ origin: String) {
        let hosts = list.filter { $0 != origin }
        UserDefaults.standard.set(hosts, forKey: key)
    }
}
