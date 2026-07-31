#include <QApplication>
#include <QQmlApplicationEngine>
#include <QtQml>
#include <QUrl>
#include <QQuickStyle>
#include <KLocalizedContext>
#include <KLocalizedString>
#include <QtLogging>

#include <cloudsend.h>

int main(int argc, char *argv[])
{
    QApplication app(argc, argv);
    KLocalizedString::setApplicationDomain("cloudsend");

    QApplication::setOrganizationName(QStringLiteral("vizbash"));
    QApplication::setOrganizationDomain(QStringLiteral("ru"));
    QApplication::setApplicationName(QStringLiteral("cloudsend"));
    QApplication::setDesktopFileName(QStringLiteral("ru.vizbash.cloudsend"));

    QApplication::setStyle(QStringLiteral("breeze"));
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE")) {
        QQuickStyle::setStyle(QStringLiteral("org.kde.desktop"));
    }

    QQmlApplicationEngine engine;

    engine.rootContext()->setContextObject(new KLocalizedContext(&engine));
    engine.loadFromModule("ru.vizbash.cloudsend", "Main");

    if (engine.rootObjects().isEmpty()) {
        return -1;
    }

    return app.exec();
}
