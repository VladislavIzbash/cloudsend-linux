import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import ru.vizbash.cloudsend

Kirigami.Dialog {
    id: root
    title: i18n("Initial setup")
    showCloseButton: false

    // Form is wider than the default minimum so labels and fields fit
    preferredWidth: Kirigami.Units.gridUnit * 24
    padding: Kirigami.Units.largeSpacing

    closePolicy: Controls.Popup.NoAutoClose

    // Exposed values so callers can read what the user entered
    readonly property alias serverBaseUrl: serverUrlField.text
    readonly property alias deviceName: deviceNameField.text    
    readonly property alias authentication: authSwitch.checked
    readonly property alias username: usernameField.text
    readonly property alias password: passwordField.text

    signal loginRequested()

    Kirigami.FormLayout {
        Controls.TextField {
            id: serverUrlField
            Kirigami.FormData.label: i18n("Server base url") + ":"
            placeholderText: "https://cloud.example.com"
            inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
        }

        Controls.TextField {
            id: deviceNameField
            Kirigami.FormData.label: i18n("Device name") + ":"
            placeholderText: "My laptop"
            // Pre-fill with the machine hostname (QSysInfo::machineHostName)
            text: SystemInfo.hostName()
        }

        Kirigami.Separator {
            Kirigami.FormData.isSection: true
        }

        Controls.Switch {
            id: authSwitch
            Kirigami.FormData.label: i18n("Authentication") + ":"
        }

        Controls.TextField {
            id: usernameField
            Kirigami.FormData.label: i18n("Username") + ":"
            enabled: authSwitch.checked
            inputMethodHints: Qt.ImhNoAutoUppercase
        }

        Kirigami.PasswordField {
            id: passwordField
            Kirigami.FormData.label: i18n("Password") + ":"
            enabled: authSwitch.checked
        }
    }

    customFooterActions: [
        Kirigami.Action {
            text: i18n("Login")
            icon.name: "go-next-symbolic"
            onTriggered: root.loginRequested()
        }
    ]

    footerLeadingComponent: RowLayout {
        Controls.BusyIndicator {}

        Controls.Label {
            text: i18n("Logging in")
        }
    }
}
