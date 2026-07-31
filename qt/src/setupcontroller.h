#pragma once

#include <QObject>
#include <QtQml/qqmlregistration.h>

class SetupController : public QObject
{
    Q_OBJECT
    QML_ELEMENT
public:
    explicit SetupController(QObject* parent = nullptr) : QObject(parent) {}

    Q_INVOKABLE void runSetup(
        const QString& baseUrl,
        const QString& deviceName,
        const bool authEnabled,
        const QString& username,
        const QString& password
    );
Q_SIGNALS:
    void success();

    void error();
};