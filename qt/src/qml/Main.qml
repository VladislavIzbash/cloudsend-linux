// Includes relevant modules used by the QML
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import ru.vizbash.cloudsend

// Provides basic features needed for all kirigami applications
Kirigami.ApplicationWindow {
    // Unique identifier to reference this object
    id: root

    width: 500
    height: 500

    // Window title
    title: "Hello World"

    // Session {
    //     id: session
    // }

    Component {
        id: receivePage
        ReceivePage {}
    }

    Component {
        id: sendPage
        SendPage {}
    }

    // First page is the receive screen, second page is the send screen.
    pageStack.initialPage: receivePage

    // Bottom tab bar to switch between the two top-level pages.
    footer: Kirigami.NavigationTabBar {
        actions: [
            Kirigami.Action {
                text: i18n("Receive")
                icon.name: "document-import-symbolic"
                checked: root.pageStack.currentItem instanceof ReceivePage
                onTriggered: root.pageStack.replace(receivePage)
            },
            Kirigami.Action {
                text: i18n("Send")
                icon.name: "document-export-symbolic"
                checked: root.pageStack.currentItem instanceof SendPage
                onTriggered: root.pageStack.replace(sendPage)
            }
        ]
    }

    // Modal setup dialog shown on top of the main window at startup
    SetupDialog {
        id: setupDialog

        onSetupCompleted: close()
    }

    Component.onCompleted: {
        if (!Cloudsend.isSetupDone()) {
            setupDialog.open()
        }
    }
}
