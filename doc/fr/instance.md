# Module `tri::instance` : deux `tri` sur la même machine

Ajouté le 10/12/2026, à la demande de l'utilisateur : quand deux `tri` tournent sur la même
machine (le sien et un essai, une version publiée et un build local), il faut savoir **qui
est qui**, et ne pas se gêner sans le savoir.

## Qui est qui

- **La version**, en petit à droite du logo (`Build::short`, `src/update.rs`) : le numéro
  d'une version publiée, la date d'un build de nuit, la **branche et le commit** d'un
  build compilé soi-même (lus par `build.rs` : `TRI_BRANCH`, `TRI_COMMIT_DATE`). Pas de
  « date de build » : `build.rs` ne repasse que quand HEAD bouge, elle serait souvent
  fausse ; la date du commit est au survol. `[gui] title_version` la masque.
- **`tri-gui --label <texte>`** : le texte dans le titre de la fenêtre (« tri — texte » :
  Dock, Cmd+Tab, barre des tâches) et dans une **pastille** à droite du logo, de couleur
  tirée du texte (deux étiquettes, deux couleurs, rien à régler). Au survol, la
  configuration, les données et le cache de l'instance : on vérifie d'un coup d'œil
  qu'un essai est bien isolé.

## Les données partagées

Deux `tri` lancés sans options partagent la configuration et le **dossier de données**
(index SQLite, état de la fenêtre, favoris, journal…). Rien ne l'interdit, mais l'index se
bloque quand les deux écrivent (« database is locked ») et, ailleurs, le dernier qui
enregistre l'emporte. Les sidecars XMP ne posent pas de problème (relus avant d'écrire,
modifications d'ailleurs détectées).

`claim(dossier)` pose un **verrou du système** (`File::try_lock`) sur `tri.lock` du dossier
de données, tenu tant que l'application tourne : libéré par le système à la fermeture comme
à un plantage, jamais de verrou fantôme. Le second `tri` (`Claim::Shared`) continue, mais le
dit **en permanence dans la barre d'état** (« données partagées avec un autre tri », le
détail au survol) et dans le journal. Verrou impossible (lecture seule…) : `Unknown`, rien
n'est dit.

Pour un essai à part : `--config` vers un fichier qui pose son propre `[data] dir` (et
`--cache` au besoin).
