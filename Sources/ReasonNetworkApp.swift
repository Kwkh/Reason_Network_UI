import SwiftUI
import AppKit

@MainActor
private final class BackgroundControl: ObservableObject {
    static let shared = BackgroundControl()
    let installer = ParticipationInstaller(home: FileManager.default.homeDirectoryForCurrentUser)
    @Published private(set) var paused = false
    @Published private(set) var busy = false
    @Published private(set) var failure: String?
    private init() { paused = installer.paused }

    func change(stop: Bool, quitting: Bool = false) async -> Bool {
        guard !busy else { return false }
        busy = true
        failure = nil
        defer { busy = false }
        do {
            if stop { try await installer.pauseBackground(untilLaunch: quitting) }
            else { try await installer.resumeBackground() }
            paused = installer.paused
            return true
        } catch {
            paused = installer.paused
            failure = error.localizedDescription
            return false
        }
    }
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        let control = BackgroundControl.shared
        guard !control.busy else { return .terminateCancel }
        guard UserDefaults.standard.bool(forKey: "stopBackgroundWhenQuitting"),
              !control.paused, control.installer.configured else { return .terminateNow }
        Task {
            let stopped = await control.change(stop: true, quitting: true)
            sender.reply(toApplicationShouldTerminate: stopped)
        }
        return .terminateLater
    }

    func applicationDidBecomeActive(_ notification: Notification) {
        for window in NSApp.windows where window.canBecomeMain {
            window.titlebarSeparatorStyle = .none
        }
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag { sender.windows.first { $0.canBecomeMain }?.makeKeyAndOrderFront(nil) }
        return true
    }
}
private enum DisplayAppearance: String, CaseIterable {
    case system = "跟随系统", light = "浅色", dark = "深色"

    var scheme: ColorScheme? {
        switch self {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }
}

@main
@MainActor
struct ReasonNetworkApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @StateObject private var background = BackgroundControl.shared
    @AppStorage("stopBackgroundWhenQuitting") private var stopWhenQuitting = false
    @StateObject private var workspaces = WorkspaceController()
    @AppStorage("displayAppearance") private var appearance = DisplayAppearance.system
    var body: some Scene {
        Window("Reason Network", id: "main") {
            Group {
                if background.busy {
                    ProgressView().controlSize(.small)
                } else if background.paused {
                    VStack(spacing: 14) {
                        Image(systemName: "pause.circle").font(.largeTitle)
                        Text(L10n.text("所有 Network 已暂停")).font(.headline)
                        Text(L10n.text("恢复后台后才能收发消息和唤醒会话。")).foregroundStyle(.secondary)
                        Button(L10n.text("启动后台")) { Task { _ = await background.change(stop: false) } }
                    }
                } else {
                    AppRootView().environmentObject(workspaces).environmentObject(workspaces.current)
                }
            }
            .frame(minWidth: 540, maxWidth: .infinity, minHeight: 520, maxHeight: .infinity)
            .task {
                if background.installer.resumeOnLaunch { _ = await background.change(stop: false) }
            }
            .overlay(alignment: .bottom) {
                if let error = background.failure { Text(error).foregroundStyle(.red).padding() }
            }
                .environment(\.locale, L10n.shared.locale)
                .onReceive(NotificationCenter.default.publisher(for: NSLocale.currentLocaleDidChangeNotification)) { _ in
                    L10n.shared.refreshSystemLanguage()
                }
                .preferredColorScheme(appearance.scheme)
        }
        .defaultSize(width: 940, height: 780)
        .windowToolbarStyle(.unified(showsTitle: false))
        .commands {
            SidebarCommands()
            CommandMenu("Connect") {
                ConnectionMenuItems(model: workspaces.current)
                    .labelStyle(.titleAndIcon)
                    .disabled(background.busy || background.paused)
                Divider()
                Button(L10n.text(background.paused ? "启动后台" : "停止所有 Network 后台"),
                       systemImage: background.paused ? "play.circle" : "stop.circle") {
                    Task { _ = await background.change(stop: !background.paused) }
                }
                .labelStyle(.titleAndIcon)
                .disabled(background.busy || (!background.paused && !background.installer.configured))
                Toggle(L10n.text("退出 App 时停止后台"), isOn: $stopWhenQuitting)
            }
            CommandMenu("Receive") {
                ReceiveMenuItems(model: workspaces.current)
                    .labelStyle(.titleAndIcon)
                    .disabled(background.busy || background.paused)
            }
            CommandGroup(replacing: .newItem) { }
            CommandGroup(after: .toolbar) {
                Picker(L10n.text("外观"), selection: $appearance) {
                    ForEach(DisplayAppearance.allCases, id: \.self) { option in
                        Text(L10n.text(option.rawValue)).tag(option)
                    }
                }.pickerStyle(.menu)
                Button(L10n.text("刷新 Network")) { Task { await workspaces.current.refresh() } }.keyboardShortcut("r").disabled(background.busy || background.paused)
            }
        }
    }
}

private struct ConnectionMenuItems: View {
    @ObservedObject var model: NetworkModel

    var body: some View {
        let network = model.directory?.networkID
        Button(L10n.text("全部接入"), systemImage: "personalhotspot") {
            if let network { Task { await model.changeAllConnections(network: network, disconnect: false) } }
        }
        .keyboardShortcut("1", modifiers: [.command, .option])
        .disabled(network == nil || model.connectionTargets(disconnect: false).isEmpty)
        Button(L10n.text("全部断开"), systemImage: "personalhotspot.slash") {
            if let network { Task { await model.changeAllConnections(network: network, disconnect: true) } }
        }
        .keyboardShortcut("0", modifiers: [.command, .option])
        .disabled(network == nil || model.connectionTargets(disconnect: true).isEmpty)
    }
}

private struct ReceiveMenuItems: View {
    @ObservedObject var model: NetworkModel

    var body: some View {
        let network = model.directory?.networkID
        Group {
            Button(L10n.text("全部设为手动接收"), systemImage: "arrow.down.circle") {
                if let network { Task { await model.changeAllReceiveModes(.pull, network: network) } }
            }
            .keyboardShortcut("2", modifiers: [.command, .option])
            Button(L10n.text("全部设为即时推送"), systemImage: "bolt.horizontal.circle") {
                if let network { Task { await model.changeAllReceiveModes(.push, network: network) } }
            }
            .keyboardShortcut("3", modifiers: [.command, .option])
        }
        .disabled(network == nil || model.onlineReceiveTargets.isEmpty)
    }
}
