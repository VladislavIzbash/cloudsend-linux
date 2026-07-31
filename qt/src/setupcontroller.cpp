#include "setupcontroller.h"

#include <cloudsend.h>

#include "util.h"

Q_INVOKABLE void SetupController::runSetup(
    const QString& baseUrl,
    const QString& deviceName,
    const bool authEnabled,
    const QString& username,
    const QString& password
) {
    cloudsend::run_setup(
        baseUrl.toUtf8().constData(),
        deviceName.toUtf8().constData(),
        authEnabled,
        username.toUtf8().constData(),
        password.toUtf8().constData(),
        makeCallback<&SetupController::success>(this),
        makeCallback<&SetupController::error>(this)
    );
}