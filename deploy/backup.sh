#!/bin/sh
# Copies the database and the uploaded photos into /backups and deletes copies past their age.
# "backup.sh" makes one copy now. "backup.sh every-night" makes one at BACKUP_HOUR each day.
set -eu
umask 077

one_backup() {
    stamp=$(date +%Y%m%d-%H%M%S)
    # A restore copies today's data first. In the same second that would replace the copy it is about to use.
    while [ -e "/backups/db-$stamp.dump" ]; do
        sleep 1
        stamp=$(date +%Y%m%d-%H%M%S)
    done
    db="/backups/db-$stamp.dump"
    photos="/backups/uploads-$stamp.tar.gz"

    # Written under another name first, so a copy that stopped halfway never looks complete.
    pg_dump --format=custom --no-owner --file="$db.part"
    pg_restore --list "$db.part" >/dev/null
    tar -czf "$photos.part" -C /uploads .
    mv "$db.part" "$db"
    mv "$photos.part" "$photos"

    # Only after a good copy, so old ones stay when new ones fail.
    find /backups -maxdepth 1 \( -name 'db-*.dump' -o -name 'uploads-*.tar.gz' -o -name '*.part' \) \
        -mtime "+${BACKUP_KEEP_DAYS:-14}" -exec rm -f {} +
    echo "backup done: $db and $photos"
}

if [ "${1:-}" != "every-night" ]; then
    one_backup
    exit 0
fi

while true; do
    # Seconds since midnight, in the container's own time zone. "08" would read as octal, so drop the 0.
    h=$(date +%H); m=$(date +%M); s=$(date +%S)
    passed=$(( ${h#0} * 3600 + ${m#0} * 60 + ${s#0} ))
    wait=$(( ${BACKUP_HOUR:-3} * 3600 - passed ))
    [ "$wait" -gt 0 ] || wait=$(( wait + 86400 ))
    sleep "$wait"
    ( one_backup ) || echo "backup FAILED at $(date), trying again tomorrow" >&2
done
