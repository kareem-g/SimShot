#!/bin/bash
# simshot's second step in macOS Recovery, after the installer: put the first-boot job on the installed system's
# Data volume (the installer moves what was on the volume before into "Previous Content"), then restart into macOS.
# Typed into Recovery's Terminal: bash /Volumes/SIMSHOT/recovery2.sh
S=/Volumes/SIMSHOT
log() { echo "$(date +%H:%M:%S) $*" | tee -a "$S/recovery2.log"; sync; }
log "start"
# The Data volume, by its APFS role ("disk3s1 (Data)"), mounted if Recovery left it unmounted.
dev=$(diskutil apfs list 2>/dev/null | awk '/APFS Volume Disk \(Role\):/ && /\(Data\)/ {print $(NF-1); exit}')
[ -n "$dev" ] || { log "FAIL no APFS volume with the Data role"; diskutil apfs list >>"$S/recovery2.log"; exit 1; }
mp() { diskutil info "$dev" | sed -n 's/^ *Mount Point: *//p'; }
D=$(mp)
if [ -z "$D" ]; then
	diskutil mount "$dev" >>"$S/recovery2.log" 2>&1
	D=$(mp)
fi
[ -n "$D" ] || { log "FAIL no Data volume"; exit 1; }
log "Data volume: $dev at $D"
[ -d "$D/private/var" ] || { log "FAIL $D holds no private/var"; exit 1; }
diskutil enableOwnership "$D" >/dev/null 2>&1
mkdir -p "$D/Library/LaunchDaemons" "$D/Library/SimShot"
cp "$S/firstboot.sh" "$S/user.env" "$S/authorized_keys" "$D/Library/SimShot/"
cp "$S/com.simshot.firstboot.plist" "$D/Library/LaunchDaemons/"
chown -R 0:0 "$D/Library/SimShot" "$D/Library/LaunchDaemons/com.simshot.firstboot.plist"
chmod 755 "$D/Library/SimShot" "$D/Library/SimShot/firstboot.sh"
chmod 600 "$D/Library/SimShot/user.env"
chmod 644 "$D/Library/LaunchDaemons/com.simshot.firstboot.plist" "$D/Library/SimShot/authorized_keys"
rm -rf "$D/Previous Content/Library/SimShot" "$D/Previous Content/Library/LaunchDaemons/com.simshot.firstboot.plist"
# Reims vGPU: Metal's error mode before the first desktop
defaults write "$D/Library/Preferences/.GlobalPreferences" METAL_ERROR_MODE -int 5
chmod 644 "$D/Library/Preferences/.GlobalPreferences.plist"
log "first-boot job in place"
# boot the installed system next, not Recovery again
sys=$(for v in /Volumes/*; do [ -d "$v/System/Library/CoreServices" ] && [ ! -d "$v/private/var/db" ] && echo "$v"; done | head -1)
[ -n "$sys" ] && bless --mount "$sys" --setBoot >/dev/null 2>&1 && log "next boot: $sys"
log "done; restarting"
reboot
