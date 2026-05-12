# Librerie Utilizzate

Nel progetto **Georuggine** sono state utilizzate le seguenti librerie (crate) per garantire efficienza e modularità:

1. **Tokio (v1.x)**: 
   - *Scopo*: Gestione dell'asincronia.
   - *Utilizzo*: Permette al server di gestire più veicoli contemporaneamente senza bloccare l'esecuzione e di gestire la comunicazione in tempo reale.

2. **Serde & Serde_JSON**:
   - *Scopo*: Serializzazione e deserializzazione dei dati.
   - *Utilizzo*: Trasforma le strutture dati Rust (come la posizione del veicolo) in formato JSON per l'invio sulla rete e viceversa.

3. **Chrono**:
   - *Scopo*: Gestione del tempo e delle date.
   - *Utilizzo*: Inserisce timestamp precisi nei log del server e nel file CSV dei movimenti.

4. **Sysinfo**:
   - *Scopo*: Monitoraggio del sistema.
   - *Utilizzo*: Implementa il requisito del PDF riguardante il log periodico dell'utilizzo della CPU da parte del server.

5. **Crossterm / Std::io**:
   - *Scopo*: Input/Output.
   - *Utilizzo*: Gestione della console per i comandi di broadcast e per l'inserimento delle credenziali.
