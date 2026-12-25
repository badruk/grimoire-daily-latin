# Daily Latin

Un widget per [Grimoire](https://github.com/grimoire-notes) (quaderni di Kindle Scribe) con un brano latino al giorno da tradurre, sopra la pagina su cui scrivi. Scegli prosa o poesia e il livello (facile, medio, difficile), traduci sul quaderno, poi apri il lessico, l'aiuto sulla sintassi o la traduzione. Funziona senza rete. Richiede Grimoire 2.3.0 o successivo.

*A [Grimoire](https://github.com/grimoire-notes) widget with a short Latin passage to translate every day, with vocabulary, hints and translation, all in Italian.*

## Installazione

- Nel Package Store di Grimoire usa il pulsante del repository (Developer mode) e inserisci `badruk/grimoire-daily-latin`; oppure
- in un quaderno apri Widget, poi Manage widgets, poi Install from repository, e inserisci `badruk/grimoire-daily-latin`.

## Come funziona

- 2.190 brani, tutti diversi: 365 per ogni combinazione di prosa o poesia e livello. Ogni elenco dà un brano al giorno in un ordine fisso, quindi per un anno non si ripete niente. Il giorno cambia a mezzanotte UTC.
- **<** e **>** passano al giorno prima e al giorno dopo, fino a un anno; un tocco sulla data torna a oggi.
- Nel lessico il numero dopo un verbo è la coniugazione (`colo 3`).
- Autori: *Appendix Vergiliana*, Apuleio, Ausonio, Catullo, Celso, Cesare, Cicerone, Columella, Cornelio Nepote, Curzio Rufo, Fedro, Floro, Gellio, Giovenale, Irzio, Ligdamo, Livio, Lucano, Lucrezio, Marziale, Orazio, Ovidio, Persio, Petronio, Plauto, Plinio il Giovane, Plinio il Vecchio, Properzio, Quintiliano, Sallustio, Seneca, Silio Italico, Stazio, *Storia Augusta*, Sulpicia, Svetonio, Tacito, Terenzio, Tibullo, Valerio Flacco, Valerio Massimo, Virgilio, Vitruvio.

## Testi

I testi latini sono di pubblico dominio e sono confrontati parola per parola con quelli della [Perseus Digital Library](https://github.com/PerseusDL/canonical-latinLit) (`make verify`); la punteggiatura e la grafia u/v sono adattate, e alcuni brani sono estratti di frasi o componimenti più lunghi. Traduzioni, lessico, aiuti e livelli sono stati scritti per questo widget con l'assistenza di un'IA (Claude) e non sono ancora stati rivisti da un docente di latino: segnala gli errori nelle issue.

Per aggiungere o correggere un brano modifica `data/prosa.txt` o `data/poesia.txt` (`#` autore in Perseus e fonte, `q` latino, `l` lessico, `h` aiuto, `t` traduzione), poi `make package`. I test si aspettano 365 brani per elenco.

## Compilare

Serve Rust con il target `wasm32-unknown-unknown`.

```
make package   # compila daily-latin.bin e aggiorna package.yaml
make test      # test, e limite di istruzioni del modulo su ogni brano
make verify    # confronta il latino con i testi di Perseus
make headless  # prova il widget nel simulatore di Grimoire (GRIMOIRE_SRC)
```

Licenza MIT, `LICENSE`.
