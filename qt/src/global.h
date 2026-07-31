#pragma once

#include <QObject>
#include <QtQml/qqmlregistration.h>

class Cloudsend : public QObject {
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
public:
    Q_INVOKABLE bool isSetupDone();

    Q_INVOKABLE QString hostName();
};
