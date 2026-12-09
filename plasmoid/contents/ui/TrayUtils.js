.pragma library

function durationText(seconds) {
    const minutes = Math.ceil(seconds / 60)
    const hours = Math.floor(minutes / 60)
    return hours > 0 ? qsTr("%1 h %2 min").arg(hours).arg(minutes % 60)
                     : qsTr("%1 min").arg(minutes)
}

function volumeIconName(volume, muted) {
    if (muted || volume <= 0)
        return "audio-volume-muted-symbolic"
    if (volume < 34)
        return "audio-volume-low-symbolic"
    if (volume < 67)
        return "audio-volume-medium-symbolic"
    return "audio-volume-high-symbolic"
}
