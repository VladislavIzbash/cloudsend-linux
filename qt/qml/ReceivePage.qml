import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as Controls
import org.kde.kirigami as Kirigami
import ru.vizbash.cloudsend

Kirigami.ScrollablePage {
    id: root

    title: i18n("Receive")

    HistoryModel {
        id: historyModel
    }

    Component.onCompleted: historyModel.refresh()

    ListView {
        id: transfers

        model: historyModel

        // Shown while there are no past transfers to list.
        Kirigami.PlaceholderMessage {
            anchors.centerIn: parent
            width: parent.width - Kirigami.Units.gridUnit * 4

            visible: transfers.count === 0

            icon.name: "document-import-symbolic"
            text: i18n("No transfers yet")
            explanation: i18n("Incoming files will appear here.")
        }

        delegate: Controls.ItemDelegate {
            id: row

            width: ListView.view.width
            hoverEnabled: false

            contentItem: RowLayout {
                spacing: Kirigami.Units.largeSpacing

                Kirigami.Icon {
                    source: model.iconName
                    fallback: "text-x-generic"
                    Layout.preferredWidth: Kirigami.Units.iconSizes.medium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.medium
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0

                    Controls.Label {
                        Layout.fillWidth: true
                        text: model.filename
                        elide: Text.ElideRight
                    }

                    Controls.Label {
                        Layout.fillWidth: true
                        text: new Date(model.completedAt * 1000)
                            .toLocaleString(Qt.locale(), Locale.ShortFormat)
                        elide: Text.ElideRight
                        font: Kirigami.Theme.smallFont
                        opacity: 0.7
                    }
                }

                Controls.Label {
                    text: model.size
                    opacity: 0.7
                }

                Kirigami.Icon {
                    source: model.status === "success" ? "open-link-symbolic" : "data-warning"
                    Layout.preferredWidth: Kirigami.Units.iconSizes.smallMedium
                    Layout.preferredHeight: Kirigami.Units.iconSizes.smallMedium
                }
            }
        }
    }
}
