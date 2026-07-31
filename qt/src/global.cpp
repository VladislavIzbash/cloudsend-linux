#include "global.h"

#include <QHostInfo>
#include <cloudsend.h>

Q_INVOKABLE bool Cloudsend::isSetupDone()
{
    return cloudsend::is_setup_done();
}

Q_INVOKABLE QString Cloudsend::hostName()
{
    return QHostInfo::localHostName();
}
