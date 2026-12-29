//! Lire et ecrire les fichiers du joueur sans jamais rien perdre : le jeu peut
//! se fermer n'importe quand, et un fichier peut s'abimer.
//!
//! A cote de `save.json`, il peut y avoir :
//! - `save.tmp`, ce qu'on est en train d'ecrire ;
//! - `save.bak`, la fois d'avant, si `save.json` est illisible ou disparu ;
//! - `save.bad.json`, un fichier illisible, garde au cas ou.
//!
//! Ecrire prend quelques millisecondes : pendant le jeu, c'est `write_later` qui
//! le fait, a cote, pour ne pas sauter d'image.

use std::{
    collections::VecDeque,
    fs::{self, File},
    io::{self, ErrorKind, Write},
    path::{Path, PathBuf},
    sync::{Condvar, Mutex, MutexGuard, PoisonError},
    thread::{self, sleep},
    time::Duration,
};

use bevy::prelude::*;
use serde::{Serialize, de::DeserializeOwned};

/// Ce qui attend d'etre ecrit, dans l'ordre. Le premier reste la tant qu'il
/// n'est pas fini.
struct Queue {
    files: VecDeque<(PathBuf, String)>,
    /// Celui qui ecrit est la.
    started: bool,
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue {
    files: VecDeque::new(),
    started: false,
});
/// La file vient de changer.
static MOVED: Condvar = Condvar::new();

fn queue() -> MutexGuard<'static, Queue> {
    QUEUE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Pareil que `write`, sans attendre que ce soit fait.
pub fn write_later(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let text = serde_json::to_string_pretty(value)?;
    let mut queue = queue();
    if !queue.started {
        let writer = thread::Builder::new().name("disk".into());
        if writer.spawn(write_all).is_err() {
            drop(queue);
            return replace(path, &text);
        }
        queue.started = true;
    }
    queue.files.push_back((path.into(), text));
    MOVED.notify_all();
    Ok(())
}

fn write_all() {
    let mut queue = queue();
    loop {
        let Some((path, text)) = queue.files.front().cloned() else {
            queue = MOVED.wait(queue).unwrap_or_else(PoisonError::into_inner);
            continue;
        };
        drop(queue);
        if let Err(error) = replace(&path, &text) {
            warn!("Impossible d'enregistrer {} : {error}", path.display());
        }
        queue = self::queue();
        queue.files.pop_front();
        MOVED.notify_all();
    }
}

fn wait_while(busy: impl Fn(&Queue) -> bool) {
    let mut queue = queue();
    while busy(&queue) {
        queue = MOVED.wait(queue).unwrap_or_else(PoisonError::into_inner);
    }
}

/// Attend que tout soit ecrit.
pub fn finish() {
    wait_while(|queue| !queue.files.is_empty());
}

/// Seulement ce fichier : attendre les autres ferait sauter une image.
fn finish_one(path: &Path) {
    wait_while(|queue| queue.files.iter().any(|(file, _)| file == path));
}

/// Remplace ce fichier d'un coup : il n'est jamais a moitie ecrit. A chaque
/// instant, lui ou sa copie est bon.
pub fn write(path: &Path, value: &impl Serialize) -> io::Result<()> {
    finish_one(path);
    replace(path, &serde_json::to_string_pretty(value)?)
}

fn replace(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(text.as_bytes())?;
    // Vraiment sur le disque avant de remplacer, en cas de coupure de courant.
    file.sync_all()?;
    drop(file);
    // Il a pu s'abimer pendant qu'on jouait : on ne copie que s'il est bon.
    let good = fs::read(path)
        .is_ok_and(|bytes| serde_json::from_slice::<serde::de::IgnoredAny>(&bytes).is_ok());
    if good {
        keep_copy(path);
    } else if path.exists() {
        fs::rename(path, path.with_extension("bad.json"))?;
    }
    fs::rename(temporary, path)?;
    if !good {
        keep_copy(path);
    }
    Ok(())
}

fn keep_copy(path: &Path) {
    if let Err(error) = fs::copy(path, path.with_extension("bak")) {
        warn!("Pas de copie de {} : {error}", path.display());
    }
}

/// Un antivirus peut bloquer un fichier un instant : on insiste un peu.
fn open(path: &Path) -> io::Result<Vec<u8>> {
    for _ in 0..5 {
        match fs::read(path) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                sleep(Duration::from_millis(40));
            }
            result => return result,
        }
    }
    fs::read(path)
}

/// Rien s'il n'a jamais existe. Illisible, il est mis de cote ; illisible ou
/// disparu, sa copie reprend sa place.
pub fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    finish_one(path);
    let (backup, bad) = (path.with_extension("bak"), path.with_extension("bad.json"));
    let blocked = match open(path) {
        Ok(bytes) => match serde_json::from_slice(&bytes) {
            Ok(value) => {
                // Un fichier d'avant les copies.
                if !backup.exists() {
                    keep_copy(path);
                }
                return Some(value);
            }
            Err(error) => {
                warn!("{} est illisible : {error}", path.display());
                let _ = fs::copy(path, &bad);
                false
            }
        },
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        // Il est peut-etre bon : on n'y touche pas.
        Err(error) => {
            warn!("{} est bloque : {error}", path.display());
            true
        }
    };
    let value = open(&backup)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if value.is_some() && !blocked {
        warn!("{} : on reprend sa copie", path.display());
        let temporary = path.with_extension("tmp");
        if let Err(error) = fs::copy(backup, &temporary).and_then(|_| fs::rename(&temporary, path))
        {
            warn!("Impossible de reparer {} : {error}", path.display());
        }
    }
    value
}

/// Efface ce fichier et ses copies : rien ne doit revenir plus tard.
pub fn remove(path: &Path) -> io::Result<()> {
    finish_one(path);
    let copies = ["bak", "tmp", "bad.json"].map(|end| path.with_extension(end));
    let mut done = Ok(());
    // Si l'un resiste, on efface quand meme les autres.
    for path in copies.iter().map(|copy| &**copy).chain([path]) {
        match fs::remove_file(path) {
            Err(error) if error.kind() != ErrorKind::NotFound => done = Err(error),
            _ => {}
        }
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, path::PathBuf, process::Command, thread::sleep, time::Duration};

    /// Un dossier vide, efface a la fin.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = env::temp_dir().join(format!("kitsu_{name}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join("save.json")
        }

        fn count(&self) -> usize {
            fs::read_dir(&self.0).unwrap().count()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    type Data = Vec<u32>;

    /// Coupe a n'importe quel octet, vide, ou plein de n'importe quoi : on
    /// retrouve la fois d'avant, et le jeu la garde ensuite.
    #[test]
    fn a_broken_file_gives_back_the_one_before() {
        let folder = Folder::new("broken");
        let path = folder.file();
        write(&path, &vec![1]).unwrap();
        write(&path, &vec![1, 2]).unwrap();
        let whole = fs::read(&path).unwrap();
        let mut broken: Vec<_> = (0..whole.len()).map(|end| whole[..end].to_vec()).collect();
        broken.extend([vec![0; 40], vec![0xFF; 40], b"{\"level\": 3}".to_vec()]);
        for bytes in broken {
            fs::write(&path, &bytes).unwrap();
            assert_eq!(read::<Data>(&path), Some(vec![1]), "{bytes:?}");
            assert_eq!(fs::read(path.with_extension("bad.json")).unwrap(), bytes);
            assert_eq!(read::<Data>(&path), Some(vec![1]));
        }
    }

    /// Sans copie, on repart de zero, mais le fichier abime reste a cote.
    #[test]
    fn a_broken_file_is_never_overwritten() {
        let folder = Folder::new("aside");
        let path = folder.file();
        for backup in [None, Some("abime aussi")] {
            fs::write(&path, "[1, 2").unwrap();
            if let Some(text) = backup {
                fs::write(path.with_extension("bak"), text).unwrap();
            }
            assert_eq!(read::<Data>(&path), None);
            write(&path, &vec![7]).unwrap();
            assert_eq!(read::<Data>(&path), Some(vec![7]));
            let bad = fs::read_to_string(path.with_extension("bad.json")).unwrap();
            assert_eq!(bad, "[1, 2");
        }
    }

    /// Un joueur efface ne revient pas par ses copies, meme si le fichier du
    /// suivant s'abime.
    #[test]
    fn what_is_removed_never_comes_back() {
        let folder = Folder::new("removed");
        let path = folder.file();
        for _ in 0..2 {
            write(&path, &vec![9, 9]).unwrap();
        }
        fs::write(&path, "oups").unwrap();
        read::<Data>(&path);
        remove(&path).unwrap();
        assert_eq!(folder.count(), 0);
        assert_eq!(read::<Data>(&path), None);
        remove(&path).unwrap();
        write(&path, &vec![1]).unwrap();
        fs::write(&path, "oups").unwrap();
        assert_eq!(read::<Data>(&path), Some(vec![1]));
    }

    /// Un fichier ecrit une seule fois, ou d'avant les copies, en a deja une.
    #[test]
    fn there_is_a_copy_from_the_start() {
        let folder = Folder::new("start");
        let path = folder.file();
        write(&path, &vec![1]).unwrap();
        fs::write(&path, "").unwrap();
        assert_eq!(read::<Data>(&path), Some(vec![1]));
        remove(&path).unwrap();
        fs::write(&path, "[5]").unwrap();
        assert_eq!(read::<Data>(&path), Some(vec![5]));
        fs::write(&path, "").unwrap();
        assert_eq!(read::<Data>(&path), Some(vec![5]));
    }

    /// Disque plein ou dossier interdit : ce qui etait enregistre reste.
    #[test]
    fn a_failed_write_changes_nothing() {
        let folder = Folder::new("failed");
        let path = folder.file();
        write(&path, &vec![1]).unwrap();
        // Un dossier a la place : impossible d'ecrire.
        fs::create_dir(path.with_extension("tmp")).unwrap();
        assert!(write(&path, &vec![2]).is_err());
        assert_eq!(read::<Data>(&path), Some(vec![1]));
    }

    /// Le jeu s'arrete a n'importe quelle etape d'un enregistrement, que le
    /// fichier soit bon, abime ou disparu : il reste l'ancien ou le nouveau.
    #[test]
    fn every_moment_of_a_write_is_safe() {
        let folder = Folder::new("moments");
        let path = folder.file();
        let (old, new) = ("[1, 1, 1]", "[2, 2, 2]");
        let cut = |text: &str| text[..4].to_string();
        for main in [Some(old.to_string()), Some(cut(old)), None] {
            let good = main.as_deref() == Some(old);
            // Ce qu'il y a deja : `bak` n'est remplace que par un bon fichier.
            let mut moments = vec![(Some(cut(new)), old.to_string())];
            moments.push((Some(new.into()), old.into()));
            if good {
                moments.push((Some(new.into()), cut(old)));
            }
            for (temporary, backup) in moments {
                let _ = fs::remove_file(&path);
                if let Some(text) = &main {
                    fs::write(&path, text).unwrap();
                }
                fs::write(path.with_extension("tmp"), temporary.unwrap()).unwrap();
                fs::write(path.with_extension("bak"), backup).unwrap();
                assert_eq!(read::<Data>(&path), Some(vec![1; 3]), "{main:?}");
                write(&path, &vec![3]).unwrap();
                assert_eq!(read::<Data>(&path), Some(vec![3]));
            }
        }
    }

    /// Il s'abime ou disparait pendant qu'on joue : enregistrer ne met pas ce
    /// fichier abime a la place de la bonne copie.
    #[test]
    fn a_good_copy_is_never_replaced_by_a_bad_file() {
        let folder = Folder::new("copy");
        let path = folder.file();
        let backup = path.with_extension("bak");
        for broken in ["", "[1, 2", "\0\0\0"] {
            write(&path, &vec![1]).unwrap();
            write(&path, &vec![2]).unwrap();
            fs::write(&path, broken).unwrap();
            write(&path, &vec![3]).unwrap();
            let kept: Data = serde_json::from_slice(&fs::read(&backup).unwrap()).unwrap();
            assert_eq!(kept, [3]);
            let bad = fs::read_to_string(path.with_extension("bad.json")).unwrap();
            assert_eq!(bad, broken);
        }
    }

    #[test]
    fn a_lost_file_comes_back() {
        let folder = Folder::new("lost");
        let path = folder.file();
        write(&path, &vec![1]).unwrap();
        write(&path, &vec![2]).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(read::<Data>(&path), Some(vec![1]));
        assert!(path.exists());
    }

    /// Un fichier bloque, par un antivirus par exemple, n'est pas abime : on ne
    /// le remplace pas.
    #[cfg(unix)]
    #[test]
    fn a_locked_file_is_not_a_broken_one() {
        use std::os::unix::fs::PermissionsExt;
        let folder = Folder::new("locked");
        let path = folder.file();
        write(&path, &vec![1]).unwrap();
        write(&path, &vec![2]).unwrap();
        let allow = |mode| fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        allow(0o000);
        assert_eq!(read::<Data>(&path), Some(vec![1]));
        allow(0o600);
        assert_eq!(read::<Data>(&path), Some(vec![2]));
        // Meme sans copie, enregistrer par-dessus ne le perd pas.
        fs::remove_file(path.with_extension("bak")).unwrap();
        allow(0o000);
        assert_eq!(read::<Data>(&path), None);
        write(&path, &vec![3]).unwrap();
        let bad = path.with_extension("bad.json");
        fs::set_permissions(&bad, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(
            serde_json::from_slice::<Data>(&fs::read(bad).unwrap()).unwrap(),
            [2]
        );
    }

    /// A cote, mais dans l'ordre : relire donne toujours le dernier, et ce qui
    /// est efface ne revient pas une fois la file vide.
    #[test]
    fn writing_later_changes_nothing_else() {
        let folder = Folder::new("later");
        let path = folder.file();
        let other = folder.0.join("other.json");
        for i in 0..20 {
            write_later(&path, &vec![i]).unwrap();
            write_later(&other, &vec![i; 3]).unwrap();
            if i % 5 == 0 {
                assert_eq!(read::<Data>(&path), Some(vec![i]));
            }
        }
        write(&path, &vec![100]).unwrap();
        finish();
        assert_eq!(read::<Data>(&path), Some(vec![100]));
        assert_eq!(read::<Data>(&other), Some(vec![19; 3]));
        write_later(&path, &vec![7]).unwrap();
        remove(&path).unwrap();
        remove(&other).unwrap();
        finish();
        assert_eq!(folder.count(), 0);
    }

    /// Un enregistrement rate n'arrete pas les suivants.
    #[test]
    fn one_failure_does_not_stop_the_others() {
        let folder = Folder::new("failure");
        let path = folder.file();
        let other = folder.0.join("other.json");
        fs::create_dir(path.with_extension("tmp")).unwrap();
        write_later(&path, &vec![1]).unwrap();
        write_later(&other, &vec![2]).unwrap();
        finish();
        assert!(!path.exists());
        assert_eq!(read::<Data>(&other), Some(vec![2]));
    }

    /// Lance par le test suivant, dans un autre programme.
    #[test]
    #[ignore = "ecrit sans fin, pour etre tue"]
    fn write_forever() {
        let Some(path) = env::var_os("KITSU_CRASH").map(PathBuf::from) else {
            return;
        };
        for i in 1.. {
            // Toujours le meme nombre partout : un melange se verrait.
            write(&path, &vec![i; 20_000]).unwrap();
        }
    }

    /// Le jeu est tue net pendant qu'il ecrit, encore et encore.
    #[test]
    fn a_crash_while_writing_loses_nothing() {
        let folder = Folder::new("crash");
        let path = folder.file();
        let mut last = 0;
        for round in 0..25 {
            let mut writer = Command::new(env::current_exe().unwrap())
                .args(["--ignored", "--exact", "disk::tests::write_forever"])
                .env("KITSU_CRASH", &path)
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap();
            sleep(Duration::from_millis(60 + round * 7));
            writer.kill().unwrap();
            writer.wait().unwrap();
            if !path.exists() {
                continue;
            }
            let text = fs::read(&path).unwrap();
            let data: Data = serde_json::from_slice(&text).expect("fichier coupe");
            assert!(data.len() == 20_000 && data.iter().all(|&one| one == data[0]));
            last = last.max(data[0]);
        }
        assert!(last > 3, "il n'a presque rien ecrit : {last}");
    }
}
