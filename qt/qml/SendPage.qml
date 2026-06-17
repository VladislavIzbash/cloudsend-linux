import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import ru.vizbash.cloudsend

Kirigami.Page {
    id: root

    title: i18n("Send")

    Kirigami.PlaceholderMessage {
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.gridUnit * 4

        icon.name: "document-export-symbolic"
        text: i18n("Send")
        explanation: i18n("Pick files to send to your devices.")
    }
}
