#pragma once

#include <QMimeDatabase>
#include <QString>

// Returns the themed icon name for a file, resolved from its name/path
// extension (no disk access) via QMimeDatabase, e.g. "application-pdf" or
// "image-jpeg". Unknown types yield a generic name; QML supplies a fallback.
inline QString iconNameForFile(const QString &path) {
    static const QMimeDatabase db;
    const QMimeType type = db.mimeTypeForFile(path, QMimeDatabase::MatchExtension);
    return type.iconName();
}
