# Livechat

Livechat est une application permettant d'afficher du texte et des images en temps réel sur l'ensemble des écrans des utilisateurs. Elle repose sur une interface web connectée à un site centralisé, assurant le partage instantané de contenu.

## Confidentialité

Dans le but d'assurer une modération minimale, les informations suivantes sont enregistrées via Discord :

- Identifiant Discord de l'utilisateur
- Contenu envoyé dans le Livechat

L'application ne conserve aucune donnée localement. Elle se limite à l'affichage d'une webview d'un site externe.

## Installation et utilisation

### Méthode 1 : Compilation et exécution avec Rust

1. Clonez le dépôt :
    ```bash
    git clone https://github.com/clxel/livechat.git
    cd livechat
    ```
2. Compilez l'application avec Tauri :
    ```bash
    npm run tauri build
    ```

### Méthode 2 : Utilisation de l'exécutable

1. Téléchargez la dernière version depuis la page [Releases](https://github.com/clxel/livechat/releases).
2. Exécutez le fichier `.exe` pour démarrer l'application.

## Démarrage automatique

Pour automatiser le lancement de l'application au démarrage du système :

1. Créez un raccourci vers le fichier exécutable.
2. Placez ce raccourci dans le dossier de démarrage de votre système :
    - Appuyez sur `Win + R`, saisissez `shell:startup` et validez.
    - Copiez le raccourci dans le dossier ouvert.

## Support

Pour toute question, suggestion ou problème, veuillez me contacter en message privé sur Discord.
