# Audit Commands Guide

Voici les commandes exactes pour valider l'audit étape par étape.
Ces commandes supposent que vous êtes à la racine du projet : `/home/zanakan/project/personal/filler-v2`.

**Pré-requis** : Assurez-vous que votre joueur est compilé.
Si vous n'avez pas `cargo` sur votre machine, utilisez le binaire déjà présent.
Si vous avez `cargo` :
```bash
cargo build --release --manifest-path solution/Cargo.toml
```

## 1. Validation Fonctionnelle (Functional)

### Test de base
Vérifie que le projet tourne contre `wall_e` sur `map00`.

```bash
./docker_image/linux_game_engine -f docker_image/maps/map00 -p1 solution/target/release/solution -p2 docker_image/linux_robots/wall_e
```

### Test 1 : Wall-E (Map 00)
Vérifiez que vous gagnez au moins 4 fois sur 5.

**Manche 1 (Vous êtes P1)**
```bash
./docker_image/linux_game_engine -f docker_image/maps/map00 -p1 solution/target/release/solution -p2 docker_image/linux_robots/wall_e
```
**Manche 2 (Vous êtes P2)**
```bash
./docker_image/linux_game_engine -f docker_image/maps/map00 -p1 docker_image/linux_robots/wall_e -p2 solution/target/release/solution
```
*(Répétez 5 fois en alternant)*

### Test 2 : H2-D2 (Map 01)
Vérifiez que vous gagnez au moins 4 fois sur 5.

**Manche 1 (Vous êtes P1)**
```bash
./docker_image/linux_game_engine -f docker_image/maps/map01 -p1 solution/target/release/solution -p2 docker_image/linux_robots/h2_d2
```
**Manche 2 (Vous êtes P2)**
```bash
./docker_image/linux_game_engine -f docker_image/maps/map01 -p1 docker_image/linux_robots/h2_d2 -p2 solution/target/release/solution
```

### Test 3 : Bender (Map 02)
Vérifiez que vous gagnez au moins 4 fois sur 5.

**Manche 1 (Vous êtes P1)**
```bash
./docker_image/linux_game_engine -f docker_image/maps/map02 -p1 solution/target/release/solution -p2 docker_image/linux_robots/bender
```
**Manche 2 (Vous êtes P2)**
```bash
./docker_image/linux_game_engine -f docker_image/maps/map02 -p1 docker_image/linux_robots/bender -p2 solution/target/release/solution
```

---

## 2. Bonus

### Test Bonus : Terminator (Map 02)
Terminator est très fort, c'est un bonus.

**Manche 1 (Vous êtes P1)**
```bash
./docker_image/linux_game_engine -f docker_image/maps/map02 -p1 solution/target/release/solution -p2 docker_image/linux_robots/terminator
```

## 3. Automatisation

Pour tout faire d'un coup, vous pouvez utiliser le script que j'ai créé :

```bash
python3 audit_test.py
```
