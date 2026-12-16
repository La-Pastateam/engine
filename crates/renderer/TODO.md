# TODO DE LA CRATE RENDERER

Objectif : une crate utilisable par n'importe quel projet (ft_vox en premier) et facile à faire grandir.

* **I.** Mise en place
* **II.** Faire tourner la copie de HumanGL telle quelle, avec un filet de tests
* **III.** Passer de vulkanalia à ash
* **IV.** Erreurs, configuration et `Context`
* **V.** Ressources : mémoire, buffers, images
* **VI.** Swapchain et cibles de rendu
* **VII.** Boucle de frame : la struct `Renderer`
* **VIII.** Outils pour les projets : shaders et pipelines
* **IX.** Documentation et version 0.1.0
* **X.** Plus tard, pour ft_vox

> **Pourquoi changer d'API à l'étape III et pas avant ou après ?**
> * Pas avant : si tu traduis en ash et que tu restructures en même temps, tu ne sauras pas, au premier bug, si c'est la traduction ou la nouvelle architecture.
> * Pas après : chaque struct (`Context`, `Swapchain`…) écrite en vulkanalia devrait être traduite une deuxième fois.
> * À l'étape III, le code est encore fait de fonctions simples, il tourne déjà dans un projet de test, et les tests de l'étape II vérifient que la traduction ne change rien.
> * Règle : **un seul type de changement par étape**.

> **Tests**
> * Tests unitaires : dans un module `#[cfg(test)] mod tests` en bas de chaque fichier, sous une section `// ── Tests ──`. Ils ne testent que de la logique pure, sans GPU : on fabrique de fausses propriétés de GPU et on vérifie le choix fait.
> * Vérifications avec GPU : un exemple dans `examples/` (un petit programme lancé avec `cargo run --example nom`) qui ouvre une fenêtre et doit se fermer avec **zéro erreur des validation layers**.

## I. Mise en place

* Commiter l'état actuel tel quel (« copie brute de HumanGL réorganisée »). Ce commit sert de point de comparaison pour toute la suite.
* Dans `lib.rs`, mettre en commentaire les `pub mod` des modules pas encore prêts, puis les réactiver un par un. La crate doit compiler **à chaque commit**.
* Garder les avertissements `unsafe_op_in_unsafe_fn` visibles. Ne pas copier le `#![allow]` de HumanGL : chaque appel `unsafe` doit être dans un bloc `unsafe {}`.
* Prendre l'habitude de lancer `cargo clippy -p renderer` et `cargo test -p renderer` avant chaque commit.

## II. Faire tourner la copie telle quelle (vulkanalia)

Le but de cette partie est de prouver que l'extraction est correcte : le projet de test utilise la crate au lieu de son dossier `vulkan/`, et rien ne change à l'écran.

* Sortir de la crate ce qui appartient à HumanGL (le projet de test le garde chez lui) :
  * `UniformBufferObject` (`resource/buffer.rs:153-184`) et l'import de `Mat4` ;
  * `create_vertex_buffer` et `create_index_buffer` (`resource/buffer.rs:67-151`) ;
  * dans `data.rs`, les groupes pipeline/descriptors et vertices/uniform, ainsi que l'import de `Vertex`.
* Ajouter la fonction encore restée dans HumanGL : `create_shader_module` (`humangl/src/vulkan/pipeline.rs:141-148`).
* Transformer en fonctions pures (qui ne lisent que leurs paramètres, sans appeler Vulkan) les choix suivants, puis les tester :
  * le type de mémoire, à partir de `memory_type_bits` et des propriétés (`resource/memory.rs`). Tests : le premier type compatible est choisi ; `None` si aucun ne convient ;
  * les familles de queues, à partir d'une liste de propriétés et d'une fonction « supporte la présentation ? » (`context/queue.rs`). Tests : graphics et present dans la même famille, dans deux familles différentes, absentes ;
  * le nombre d'échantillons MSAA (`context/physical_device.rs`). Test : le plus grand supporté est choisi ; repli sur `_1` ;
  * le format de surface, le mode de présentation et l'extent (`swapchain.rs`). Tests : sRGB préféré, MAILBOX sinon FIFO, extent borné entre min et max ;
  * le format de profondeur (`resource/format.rs`). Tests : le premier candidat supporté est choisi ; erreur si aucun ;
  * les masques des transitions d'image (`resource/image.rs:92-114`). Tests : chaque transition connue donne les bons masques ; une transition inconnue renvoie une erreur.
* Vérif : le projet de test compile avec `renderer` en dépendance, s'affiche comme avant, gère le redimensionnement, et `cargo test` passe.

## III. Passer de vulkanalia à ash

Une traduction un pour un : **mêmes fichiers, mêmes fonctions, même structure**. Aucune nouvelle abstraction à cette étape.

* `Cargo.toml` :
  * retirer `vulkanalia` et `winit` ;
  * ajouter `ash`, `ash-window` (création de la surface) et `raw-window-handle` (le trait standard qui donne les poignées natives d'une fenêtre) ;
  * vérifier sur crates.io les versions compatibles entre elles.
* Traduire module par module, dans l'ordre des dépendances : `validation` → `instance` → `queue` → `physical_device` → `device` → `memory` → `command` → `image` / `buffer` / `format` → `swapchain` → `render/*` → `sync`.
* Changements propres à ash :
  * les builders deviennent `vk::XxxInfo::default().champ(...)` ;
  * les extensions (surface, swapchain, debug utils) passent par leurs propres loaders, par exemple `ash::khr::swapchain::Device` ;
  * les erreurs deviennent des `vk::Result`.
* `context/instance.rs` et `swapchain.rs` ne prennent plus de `winit::Window`. À la place :
  * les poignées `impl HasDisplayHandle + HasWindowHandle` ;
  * une taille `(width, height)` en `u32`.
* Ajouter la création de la surface (elle était dans `humangl/src/app.rs:77`) avec `ash_window::create_surface`.
* Ne plus activer les validation layers au niveau du device (`context/device.rs`) : c'est déprécié, seule l'instance compte.
* Vérif : les tests de l'étape II passent sans changer leur logique, le projet de test (passé à ash lui aussi) s'affiche comme avant, et les validation layers ne signalent aucune erreur.

## IV. Erreurs, configuration et `Context`

* Remplacer `SuitabilityError` et `anyhow` par une enum `RendererError` (avec `thiserror`) et un alias `Result<T>` propre à la crate.
  * Pourquoi : dans une bibliothèque, l'appelant doit pouvoir distinguer les erreurs avec `match`. `anyhow` convient aux applications, pas aux bibliothèques.
  * Test : le message de chaque variante. Ça corrige au passage le bug « Missing Missing … » (`error.rs:6`).
* Créer une struct `RendererConfig` qui remplace les valeurs codées en dur :
  * nom de l'application (`context/instance.rs:26`) ;
  * version de l'API (1.3 conseillée pour l'étape VI) ;
  * validation activée ou non ;
  * vsync ;
  * MSAA voulu ;
  * nombre de frames en vol (`sync.rs:8`) ;
  * couleur de fond.

  Test : les valeurs de `Default`.
* Ne plus exiger l'anisotropie (`context/physical_device.rs:29`, `context/device.rs:55`). Elle deviendra une option quand il y aura des textures.
* Créer une struct `Context` : entry, instance, messenger, surface, physical device, `QueueFamilyIndices` (calculé **une seule fois**), device et queues.
  * Elle remplace le premier groupe de `AppData`.
  * Implémenter `Drop` dans le bon ordre (device, surface, messenger, instance). Rust détruit les champs dans leur ordre de déclaration, mais un `Drop` explicite est plus clair pour des handles Vulkan.
* Compter les erreurs de validation dans `debug_callback`, par exemple avec un `AtomicUsize`, et exposer ce compteur. C'est lui que les exemples vérifieront à la fermeture.
* Première API publique sûre : `Context::new(...)` ne doit pas être `unsafe`. Les blocs `unsafe` restent à l'intérieur, chacun avec une ligne `// SAFETY:` qui explique pourquoi l'appel est correct.
* Vérif : un exemple `examples/context.rs` crée la fenêtre et le `Context`, affiche le nom du GPU choisi, puis se ferme sans erreur de validation.

## V. Ressources : mémoire, buffers, images

* Créer une struct `Buffer` (handle, mémoire, taille) avec une méthode de destruction ou un `Drop`.
* Remplacer les 11 arguments de `create_image` (`resource/image.rs:10-22`) par une struct de description (extent, format, usage, mip levels, samples, nombre de couches, type de vue). Le nombre de couches prépare la cubemap et les texture arrays.
* Créer une struct `Image` (image, mémoire, vue).
* Ajouter un upload générique : `&[T]` vers un buffer device-local, en passant par un staging buffer. Il remplace les anciennes fonctions vertex/index.
* Les commandes ponctuelles (`command.rs:66-103`) :
  * utiliser leur propre pool ;
  * remplacer `queue_wait_idle` par une fence, qui n'attend que cette commande et pas toute la queue.
* `create_command_buffers` (`command.rs:49-64`) ne doit plus dépendre de l'appelant pour vider le `Vec`.
* Ne plus passer `&mut AppData` aux fonctions qui ne font que lire (`resource/memory.rs:10` et les autres) : leur passer seulement ce dont elles ont besoin.
* Vérif : l'exemple envoie un buffer au GPU et le relit, et les données sont identiques. C'est aussi un test `#[ignore]`, à lancer avec `cargo test -- --ignored` sur une machine avec GPU.

## VI. Swapchain et cibles de rendu

* Créer une struct `Swapchain` : swapchain, images, vues, format, extent, avec `Drop`.
* Ajouter `recreate(width, height)` qui passe l'ancienne swapchain dans `old_swapchain` (aujourd'hui toujours `null`, `swapchain.rs:124`).
* Choisir le mode de présentation selon `config.vsync`. Mettre à jour les tests de l'étape II.
* **Décision à prendre : render pass classique ou *dynamic rendering* (Vulkan 1.3).**
  * Le dynamic rendering supprime les objets render pass et framebuffer : on indique directement, au début de chaque passe, les images où dessiner.
  * Recommandé : `render/render_pass.rs` et `render/framebuffer.rs` disparaissent, ajouter une passe (les ombres de ft_minecraft) devient simple, et la résolution MSAA reste gérée.
* Créer une struct `RenderTargets` : image couleur MSAA et image de profondeur, recréées avec la swapchain (`render/attachment.rs`).
* Vérif : un exemple qui redimensionne, minimise et restaure la fenêtre sans erreur de validation.

## VII. Boucle de frame : la struct `Renderer`

* Créer une struct `FrameSync` par frame en vol : sémaphore « image disponible », fence, command pool et command buffer.
* Créer un sémaphore « rendu fini » **par image de swapchain**. C'est le correctif de HumanGL (commit `fe4dbb7`) : ne pas le perdre.
* Créer une struct `Renderer` qui regroupe `Context`, `Swapchain`, `RenderTargets` et les `FrameSync`.
  * `new(poignées de fenêtre, taille, config)` ;
  * `begin_frame()`, qui rend `Option<Frame>` : `None` si la swapchain est périmée ou la fenêtre minimisée ;
  * `end_frame(frame)` ;
  * `resize(width, height)` ;
  * `wait_idle()`.
* `Frame` expose le command buffer, l'extent et l'index de l'image. Le projet y enregistre ses propres commandes.
* `Drop` de `Renderer` : `wait_idle`, puis destruction dans l'ordre inverse de création.
* Vérif : `examples/clear.rs`, une fenêtre remplie de la couleur de la config. Elle se redimensionne, se minimise et se ferme avec zéro erreur de validation et zéro objet oublié (les validation layers signalent les objets non détruits).

## VIII. Outils pour les projets : shaders et pipelines

* `create_shader_module` à partir de `&[u8]` en SPIR-V (le code binaire des shaders), avec `ash::util::read_spv`, qui gère l'alignement. Retirer l'`unwrap` d'origine (`pipeline.rs:142` dans HumanGL). Test : des octets invalides renvoient une erreur, pas un panic.
* Créer un trait `VertexLayout` (bindings et attributs) que le projet implémente pour son propre type de vertex. La crate ne connaît aucun format de vertex.
* Créer un builder de pipeline avec des valeurs par défaut raisonnables et un **viewport et scissor dynamiques**. HumanGL recrée tout son pipeline à chaque redimensionnement ; ici, ce ne sera plus nécessaire.
* La crate n'utilise aucun type de maths : les matrices passent en `[f32; 16]` ou en octets. Elle reste ainsi compatible avec ft_newton, qui interdit les bibliothèques de calcul.
* Vérif : `examples/triangle.rs`, un triangle de couleur avec vertex buffer et push constants, sans erreur de validation.

## IX. Documentation et version 0.1.0

* Commentaires `///` sur chaque élément public, et `cargo doc --open` sans avertissement.
* Un `README.md` pour la crate : ce qu'elle fait, ce qu'elle laisse au projet, et un exemple minimal (celui de `clear.rs`).
* Taguer `renderer-v0.1.0`. Les projets fixent cette version (`rev` ou `tag`) dans leur `Cargo.toml`.
* Vérif : un projet de test construit sa fenêtre et son rendu **uniquement** avec l'API publique, sans toucher à des champs internes.

## X. Plus tard, pour ft_vox

À faire quand ft_vox en a besoin, pas avant.

* Textures : image à partir de pixels, sampler, mipmaps.
* Texture array (les blocs) et cubemap (la skybox), en s'appuyant sur le nombre de couches de l'étape V.
* Sous-allocation de mémoire : une grosse allocation découpée en morceaux, au lieu d'un `vkAllocateMemory` par buffer (la limite est souvent d'environ 4 096). La logique de découpage (alignement, blocs libres) est pure : **à tester unitairement**.
* Uploads groupés et non bloquants pendant que le jeu tourne (chunks).
* Destruction différée : un buffer n'est détruit qu'une fois la frame qui l'utilisait terminée. File d'attente par frame, **à tester unitairement**.
* Dessiner beaucoup d'objets : instancing, puis draw indirect.
