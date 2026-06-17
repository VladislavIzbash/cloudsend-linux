import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import ru.vizbash.cloudsend

Kirigami.Page {
    id: root

    title: i18n("Receive")

    Kirigami.PlaceholderMessage {
        anchors.centerIn: parent
        width: parent.width - Kirigami.Units.gridUnit * 4

        icon.name: "document-import-symbolic"
        text: i18n("Receive")
        explanation: i18n("Incoming files will appear here.")
    }
}
