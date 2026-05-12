# Georuggine: Fleet Geolocation System
**Autore:** Johnprice Osagie

Georuggine è un sistema di geolocalizzazione distribuito sviluppato in Rust per la gestione di una flotta di veicoli e la comunicazione client-server.

## Requisiti Funzionali

### 1. Gestione Utenti
- **Registrazione e Autenticazione**: Ogni utente accede tramite account e password.
- **Tracciamento**: Una volta registrato, la posizione (coordinate geografiche) viene inviata al server ogni 30 secondi.

### 2. Stati dell'Utente
Il sistema gestisce tre stati principali:
- **Sconnesso**: L'utente non è attivo nel sistema.
- **Fermo**: La posizione dell'utente non è cambiata per almeno 3 minuti.
- **In Movimento**: Rilevato al primo cambiamento di coordinate. La transizione a "Fermo" avviene dopo 3 minuti di inattività.

### 3. Simulazione del Movimento
Il movimento dei veicoli può essere simulato tramite:
- Lettura di sequenze di coordinate da file.
- Definizione di punti di partenza e arrivo con pause programmate.
- Inserimento manuale tramite interfaccia.
- Generatore pseudo-casuale di posizioni.

### 4. Analisi del Movimento
Il server analizza i dati per fornire:
- Tragitto percorso.
- Velocità media.
- Durata complessiva del movimento e delle pause.
- Report su intervalli programmabili (giorno, settimana, mese).

### 5. Comunicazione
- **Broadcast**: Il server invia messaggi a tutti gli utenti connessi.
- **Diretta**: Messaggi tra server e singolo utente (bidirezionale).

## Requisiti Tecnici

- **Multiplatform**: Supporto per almeno due piattaforme (Windows, Linux, macOS, Android, iOS).
- **Monitoraggio Prestazioni**:
    - Log del consumo CPU ogni 2 minuti.
    - Monitoraggio della dimensione dell'eseguibile.
- **Architettura**: Approccio modulare e minimale.

## Struttura del Progetto

Il progetto è organizzato in modo modulare:
- `client`: Logica per l'invio delle coordinate e ricezione messaggi.
- `server`: Gestione database utenti, analisi dei percorsi e messaggistica.
- `common`: Strutture dati condivise (posizioni, pacchetti di comunicazione).
- `simulation`: Motore di emulazione dei percorsi.

## Funzionalità Implementate (6/6 Punti)

- [x] **Autenticazione**: Login obbligatorio per i veicoli (`john` e `francesco`).
- [x] **Simulazione Realistica**: Lettura percorsi da `route.txt` con tempi di sosta.
- [x] **Monitoraggio CPU**: Log automatico delle prestazioni del server ogni 2 min.
- [x] **Logica di Stato**: Rilevamento automatico di veicolo "Fermo" o "In Movimento".
- [x] **Motore di Analisi**: Calcolo distanza (Haversine), velocità simulata e riepilogo finale.
- [x] **Persistenza**: Salvataggio di tutti i dati in `positions_log.csv`.
- [x] **Broadcast**: Invio di messaggi dalla centrale a tutti i veicoli in tempo reale.

## Documentazione Aggiuntiva
- [librerie.md](./librerie.md): Dettaglio dei pacchetti Rust utilizzati.
- [struttura_progetto.md](./struttura_progetto.md): Spiegazione dell'architettura dei file.

## Istruzioni per l'Uso

### 1. Avvio Server
```bash
cargo run --bin server
```
*Dalla console del server puoi digitare messaggi e premere Invio per inviarli a tutti i veicoli.*

### 2. Avvio Client
```bash
cargo run --bin client
```
*Utenti disponibili:*
- `john` / `rust123`
- `francesco` / `rust456`

---
*Progetto sviluppato da Johnprice Osagie per il corso di Programmazione di Sistema.*
