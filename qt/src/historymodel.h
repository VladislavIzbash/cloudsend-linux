#pragma once

#include <QAbstractListModel>
#include <QtQml/qqmlregistration.h>
#include <QMimeDatabase>

namespace cloudsend {
struct TransferRecord;
}

class HistoryModel : public QAbstractListModel {
    Q_OBJECT
    QML_ELEMENT

public:
    ~HistoryModel();

    Q_INVOKABLE void refresh();

    int rowCount(const QModelIndex& parent) const override;

    QVariant data(const QModelIndex& index, int role) const override;

    QHash<int, QByteArray> roleNames() const override;

private:
    QMimeDatabase mimeDatabase;

    cloudsend::TransferRecord* records = nullptr;
    size_t recordsLen = 0;
};