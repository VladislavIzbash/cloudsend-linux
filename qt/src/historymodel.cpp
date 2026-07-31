#include "historymodel.h"

#include <cloudsend.h>

enum Role {
    Filename = Qt::UserRole + 1,
    Successful,
    Size,
    CompletedAt,
    IconName,
};

HistoryModel::~HistoryModel() {
    if (this->records != nullptr) {
        cloudsend::transfer_record_list_free(this->records, this->recordsLen);
    }
}

void HistoryModel::refresh() {
    beginResetModel();
    this->records = cloudsend::history_list(&this->recordsLen);
    endResetModel();
}

int HistoryModel::rowCount(const QModelIndex& parent) const {
    return recordsLen;
}

QVariant HistoryModel::data(const QModelIndex& index, int role) const {
    auto row = index.row();
    if (row < 0 || row  >= this->recordsLen) {
        return QVariant();
    }

    auto record = &this->records[row];
    switch (role) {
    case Role::Filename:
        return QString::fromUtf8(record->filename);
    case Role::CompletedAt:
        return (qlonglong)record->completed_at;
    case Role::IconName: {
        auto filename = QString::fromUtf8(record->filename);
        auto type = this->mimeDatabase.mimeTypeForFile(filename, QMimeDatabase::MatchExtension);
        return type.iconName();
    }
    case Role::Size: {
        auto size = cloudsend::format_size(record->size);
        auto sizeStr = QString::fromUtf8(size);
        cloudsend::free_str(size);
        return sizeStr;
    }
    case Role::Successful:
        return record->success;
    default:
        return QVariant();
    }
}

QHash<int, QByteArray> HistoryModel::roleNames() const {
    QHash<int, QByteArray> roles;
    roles[Role::Filename] = "filename"; 
    roles[Role::Successful] = "successful";
    roles[Role::CompletedAt] = "completedAt";
    roles[Role::IconName] = "iconName";
    roles[Role::Size] = "size";
    return roles;
}
