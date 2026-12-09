#include <cstdio>

#include <QCoreApplication>
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusMetaType>
#include <QDBusVariant>
#include <QDBusVirtualObject>
#include <QProcess>
#include <QProcessEnvironment>
#include <QSet>
#include <QTimer>

struct VaultInfo {
    QString name;
};
Q_DECLARE_METATYPE(VaultInfo)

QDBusArgument &operator<<(QDBusArgument &argument, const VaultInfo &vault)
{
    argument.beginStructure();
    argument << vault.name << QStringLiteral("/vault") << QStringLiteral("/mnt/vault")
             << quint16(1) << QString() << QStringList() << false;
    argument.endStructure();
    return argument;
}

const QDBusArgument &operator>>(const QDBusArgument &argument, VaultInfo &vault)
{
    QString device, mount, message;
    quint16 state;
    QStringList activities;
    bool offline;
    argument.beginStructure();
    argument >> vault.name >> device >> mount >> state >> message >> activities >> offline;
    argument.endStructure();
    return argument;
}

const QStringList names = {
    "org.freedesktop.UPower", "org.kde.ScreenBrightness", "org.kde.KWin.NightLight",
    "org.freedesktop.UPower.PowerProfiles", "org.kde.kded6"
};

class Services : public QDBusVirtualObject {
public:
    explicit Services(const QString &owner, bool replacement = false)
        : bus(QDBusConnection::connectToBus(QDBusConnection::SessionBus, owner)),
          replacement(replacement)
    {}

    void start()
    {
        if (!bus.registerVirtualObject("/", this, QDBusConnection::SubPath))
            qFatal("Could not register D-Bus fixture objects");
        for (const auto &name : names) {
            if (!bus.registerService(name))
                qFatal("Could not own %s", qPrintable(name));
        }
    }

    QString introspect(const QString &) const override { return {}; }

    bool handleMessage(const QDBusMessage &message, const QDBusConnection &connection) override
    {
        const int level = replacement ? 82 : 64;
        const auto path = message.path();
        const auto member = message.member();
        const auto interface = message.interface();
        QVariant result;
        if (member == "GetAll") {
            if (path == "/org/freedesktop/UPower/devices/DisplayDevice") {
                result = QVariantMap{{"IsPresent", true}, {"Type", 2u}, {"State", 2u},
                                     {"Percentage", double(level)}, {"TimeToEmpty", qlonglong(0)},
                                     {"TimeToFull", qlonglong(0)}, {"IconName", "battery-good-symbolic"}};
            } else if (path == "/org/kde/ScreenBrightness/panel") {
                result = QVariantMap{{"Label", "Panel"}, {"IsInternal", true},
                                     {"Brightness", level}, {"MaxBrightness", 100}};
            } else if (path == "/org/kde/KWin/NightLight") {
                const uint temperature = replacement ? 5200 : 4200;
                result = QVariantMap{{"available", true}, {"enabled", true}, {"running", true},
                                     {"inhibited", false}, {"currentTemperature", temperature},
                                     {"targetTemperature", temperature}};
            } else if (path == "/org/freedesktop/UPower/PowerProfiles") {
                const QVariantMap saver{{"Profile", "power-saver"}, {"Driver", "test"}};
                const QVariantMap balanced{{"Profile", "balanced"}, {"Driver", "test"}};
                const QVariantMap performance{{"Profile", "performance"}, {"Driver", "test"}};
                const QList<QVariantMap> profiles{ saver, balanced, performance };
                result = QVariantMap{
                    {"ActiveProfile", replacement ? "performance" : "balanced"},
                    {"Profiles", QVariant::fromValue(profiles)},
                    {"PerformanceDegraded", QString()},
                    {"ActiveProfileHolds", QVariant::fromValue(QList<QVariantMap>{})}
                };
            }
        } else if (member == "Get" && path == "/org/kde/ScreenBrightness") {
            result = QVariant::fromValue(QDBusVariant(QStringList{"panel"}));
        } else if (member == "availableDevices" && path == "/modules/plasmavault") {
            result = QVariant::fromValue(QList<VaultInfo>{{replacement ? "Replacement vault" : "First vault"}});
        } else if (member == "hasOpenVaults" && path == "/modules/plasmavault") {
            result = true;
        } else if (replacement && member == "inhibit" && path == "/org/kde/KWin/NightLight") {
            result = 1u;
        } else if (replacement && member == "uninhibit" && path == "/org/kde/KWin/NightLight") {
            QTimer::singleShot(0, this, [this] { releaseService("org.kde.KWin.NightLight"); });
            return true;
        }
        if (replacement && ((member == "Set" && path == "/org/freedesktop/UPower/PowerProfiles")
                            || (member == "closeVault" && path == "/modules/plasmavault"))) {
            qFatal("Replacement owner received stale offline command: %s", qPrintable(member));
        }

        const bool pendingNightLight = member == "inhibit" && interface == "org.kde.KWin.NightLight"
            && path == "/org/kde/KWin/NightLight";
        const bool pendingBrightness = member == "SetBrightness" && interface == "org.kde.ScreenBrightness.Display"
            && path == "/org/kde/ScreenBrightness/panel";
        const bool pendingProfile = member == "Set" && interface == "org.freedesktop.DBus.Properties"
            && path == "/org/freedesktop/UPower/PowerProfiles";
        const bool pendingVault = member == "closeVault" && interface == "org.kde.plasmavault"
            && path == "/modules/plasmavault";
        const bool pendingBattery = member == "GetAll" && interface == "org.freedesktop.DBus.Properties"
            && !pending.isEmpty() && path == "/org/freedesktop/UPower/devices/DisplayDevice";
        if (!replacement && (pendingNightLight || pendingBrightness || pendingProfile || pendingVault || pendingBattery)) {
            if (pending.isEmpty()) {
                // Make Battery start another read while the other controllers have commands pending.
                auto changed = QDBusMessage::createSignal("/org/freedesktop/UPower/devices/DisplayDevice",
                    "org.freedesktop.DBus.Properties", "PropertiesChanged");
                changed << QStringLiteral("org.freedesktop.UPower.Device") << QVariantMap{} << QStringList{};
                if (!connection.send(changed))
                    qFatal("Could not invalidate fixture battery properties");
            }
            const bool firstCall = !pending.contains(member);
            pending.insert(member);
            if (firstCall && pending.size() == 5) {
                // Release the names while the original connection still holds the calls open.
                QTimer::singleShot(0, this, [this] {
                    for (const auto &name : names)
                        releaseService(name);
                });
            }
            return true;
        }

        if (!result.isValid())
            return false;
        return connection.send(message.createReply(result));
    }

private:
    void releaseService(const QString &name)
    {
        if (!bus.unregisterService(name))
            qFatal("Could not release %s", qPrintable(name));
    }

    QDBusConnection bus;
    bool replacement;
    QSet<QString> pending;
};

int main(int argc, char **argv)
{
    QCoreApplication app(argc, argv);
    if (argc != 3 || qEnvironmentVariableIsEmpty("DBUS_SESSION_BUS_ADDRESS"))
        qFatal("Run this fixture with dbus-run-session and supply the QML test runner and test directory");
    qDBusRegisterMetaType<QList<QVariantMap>>();
    qDBusRegisterMetaType<VaultInfo>();
    qDBusRegisterMetaType<QList<VaultInfo>>();

    Services first("first");
    Services replacement("replacement", true);
    QProcess qml;
    qml.setProcessChannelMode(QProcess::MergedChannels);
    auto environment = QProcessEnvironment::systemEnvironment();
    environment.insert("DBUS_SYSTEM_BUS_ADDRESS", environment.value("DBUS_SESSION_BUS_ADDRESS"));
    qml.setProcessEnvironment(environment);
    QObject::connect(&qml, &QProcess::readyReadStandardOutput, &app, [&] {
        while (qml.canReadLine()) {
            const auto line = qml.readLine();
            fputs(line.constData(), stdout);
            if (line.contains("Start first D-Bus owner"))
                first.start();
            if (line.contains("Start replacement D-Bus owner"))
                replacement.start();
        }
    });
    QObject::connect(&qml, &QProcess::finished, &app, [&] {
        fputs(qml.readAllStandardOutput().constData(), stdout);
        app.exit(qml.exitStatus() == QProcess::NormalExit ? qml.exitCode() : 1);
    });
    QObject::connect(&qml, &QProcess::errorOccurred, &app, [&](QProcess::ProcessError error) {
        if (error == QProcess::FailedToStart)
            qFatal("Could not launch qmltestrunner");
    });
    qml.start(QString::fromLocal8Bit(argv[1]), {"-input", QString::fromLocal8Bit(argv[2])});
    return app.exec();
}
