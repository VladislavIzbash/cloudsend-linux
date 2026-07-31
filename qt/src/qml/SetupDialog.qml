import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import org.kde.kirigami as Kirigami
import ru.vizbash.cloudsend

Kirigami.Dialog {
    id: root

    signal setupCompleted()

    title: i18n("Initial setup")
    showCloseButton: false
    preferredWidth: Kirigami.Units.gridUnit * 24
    padding: Kirigami.Units.largeSpacing
    closePolicy: Popup.NoAutoClose

    QtObject {
        id: state
        property bool inputEnabled: true
    }

    SetupController {
        id: setupController

        onSuccess: {
            root.footerLeadingComponent = null
            setupCompleted()
        }

        onError: {
            root.footerLeadingComponent = errorInd
            state.inputEnabled = true
        }
    }

    function runSetup() {
        root.footerLeadingComponent = loadingInd
        state.inputEnabled = false
        setupController.runSetup(
            serverUrlField.text,
            deviceNameField.text,
            authSwitch.checked,
            usernameField.text,
            passwordField.text
        )
    }

    Kirigami.FormLayout {
        TextField {
            id: serverUrlField
            enabled: state.inputEnabled
            Kirigami.FormData.label: i18n("Server base url") + ":"
            placeholderText: "https://cloud.example.com"
            inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
        }

        TextField {
            id: deviceNameField
            enabled: state.inputEnabled
            Kirigami.FormData.label: i18n("Device name") + ":"
            placeholderText: "My laptop"
            text: Cloudsend.hostName()
        }

        Kirigami.Separator {
            Kirigami.FormData.isSection: true
        }

        Switch {
            id: authSwitch
            enabled: state.inputEnabled
            Kirigami.FormData.label: i18n("Authentication") + ":"
        }

        TextField {
            id: usernameField
            enabled: authSwitch.checked && state.inputEnabled
            Kirigami.FormData.label: i18n("Username") + ":"
            inputMethodHints: Qt.ImhNoAutoUppercase
        }

        Kirigami.PasswordField {
            id: passwordField
            enabled: authSwitch.checked && state.inputEnabled
            Kirigami.FormData.label: i18n("Password") + ":"
        }
    }

    customFooterActions: [
        Kirigami.Action {
            text: i18n("Login")
            enabled: state.inputEnabled
            icon.name: "go-next-symbolic"
            onTriggered: runSetup()
        }
    ]

    footerLeadingComponent: null

    Component {
        id: loadingInd

        RowLayout {
            BusyIndicator {}

            Label {
                text: i18n("Logging in")
            }
        }
    }
    Component {
        id: errorInd

        Label {
            text: i18n("Error")
            color: Kirigami.Theme.negativeTextColor
        }
    }
}
