# Struttura del Progetto

Il progetto è suddiviso in moduli per garantire la massima manutenibilità:

### 1. `src/common/mod.rs`
- **Scopo**: Definizione del protocollo di comunicazione.
- **Contenuto**: Struttura `Position` (coordinate GPS), enum `UserState` (Fermo/In Movimento), ed enum `Message` (Login, Posizione, Broadcast).

### 2. `src/server/main.rs`
- **Scopo**: Il "cervello" del sistema (Centrale Operativa).
- **Funzioni chiave**:
  - `main`: Avvia l'ascolto sulla porta 8080 e monitora la CPU.
  - `calculate_distance`: Implementa la formula di Haversine per la distanza reale.
  - Gestisce l'autenticazione, la logica di sosta e il salvataggio CSV.

### 3. `src/client/main.rs`
- **Scopo**: Il dispositivo a bordo del veicolo.
- **Funzioni chiave**:
  - Legge il percorso da `route.txt`.
  - Gestisce l'input utente per il login.
  - Invia periodicamente la posizione e ascolta i messaggi broadcast della centrale.

### 4. `route.txt`
- **Scopo**: Configurazione del percorso simulato.
- **Formato**: `Lat, Lon, Nome Tappa, Secondi di attesa`.

### 5. `positions_log.csv`
- **Scopo**: Database testuale persistente che registra tutti i movimenti dei veicoli loggati.
