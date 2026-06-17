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

    Session {
        id: session
    }

    // Set the first page that will be loaded when the app opens
    // This can also be set to an id of a Kirigami.Page
    pageStack.initialPage: Kirigami.Page {
        Controls.Label {
            // Center label horizontally and vertically within parent object
            anchors.centerIn: parent
            text: "Hel Worl!"
        }
    }

    // Modal setup dialog shown on top of the main window at startup
    SetupDialog {
        id: setupDialog

        onSetupCompleted: close()
    }

    Component.onCompleted: {
        if (session.state == Session.Uninit) {
            setupDialog.open()
        }
    }
}
