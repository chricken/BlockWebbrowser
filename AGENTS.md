# Übersicht
Mich nervt, dass es nur so wenige Webbrowser gibt. So viele Projekte bauen auf Chrome/Chromium auf, einige auf Firefox/Gecko, Safari interessiert mich nicht.
Da habe ich mir gedacht, wie schwer kann es sein, einen eigenen Webbrowser zu bauen. Insbesondere mit KI Agenten Hilfe wäre das doch möglich.

Ich möchte, dass es er auf Basis von Rust gebaut wird, da diese Sprache der KI anscheinend sehr entgegen kommt und trotzdem einigermaßen schnell ist.

Die App soll schrittweise erstellt werden. Zunächst muss der Umfang begrenzt werden und ich will einfach nur ein DOM anzeigen.
Weitere Funktionen sollten dann schrittweise dazu kommen.

Da ich Webdev bin möchte ich natürlich ein paar Features haben, die mir helfen, dazu später mehr.

# Selfcare
Speichere die Anweisungen in de AGENTS.md. Du sollst auch in der lage sein, diese zu ändern. 
Speichere Erinnerungen und Entscheidungen in der MEMORY.md
Speichere Erledigtes und Änderungen in der HISTORY.md
Speichere Unerledigtes in eine TODO.md

## Struktur
Ich kenne mich in Rust nicht aus, daher brauche ich Hilfe bei der Strukturierung des Projekts. Allerdings bin ich mir sicher, dass die Software stark modularisiert sein muss. 
Ich möchte, dass alle Funktionen (Lesezeichenmanagement, History-Management, etc) eigene Module sind, so dass sie leicht austauschbar sind. Die Module sollen über eine Standard-Schnittstelle reden, ähnlich wie Microservices, aber nicht http sondern etwas schnelleres.

## Module

### Framer (DOM)
In der ersten Version soll das Programm nur ein DOM-Renderer Modul haben. Wir nennen ihn Framer. Dieser soll eine DOM-Struktur rendern und darstellen.
Das Besondere: Der Framer soll mit einem Virtuellen DOM arbeiten. Das heißt, das DOM wird übersetzt in verschachtelte Objekte, die beim Rendern iteriert werden.
Hinweis: Das virtuelle DOM soll künftig "ObjectDOM" heißen. Jedes Element ist ein Objekt mit einmaliger ID, Typ und Kindern (siehe MEMORY.md).

### Adressleiste
Die Adressleiste soll einfach ein Eingabefeld sein, das den gewünschten Pfad entgegen nimmt, die Adresse abfragt und den resultierenden Code an den Framer übergibt.
Sie wird in einem Fenster des Fenstermanagers **dough** angezeigt.

### dough (Fenstermanager)
Eigenes Modul, das Fenster verwaltet. Fenster sind floating Elemente mit einem Anfasser (gerasterte Fläche, oben oder links) zum Verschieben. Fenster können an den Rand des Programmfensters andocken; beim Anlegen wird dem Fenstermanager als Parameter mitgegeben, an welchen Kanten (Top/Bottom/Left/Right) das Element andocken darf. Klick auf ein Fenster holt es in den Vordergrund (Z-Order). Fenster sind per Resize-Griff skalierbar.

### Ansicht (ansicht)
Modul zur Umschaltung der Inhalts-Ansicht: Umrisse (Kästen), Baum (auf-/zuklappbar), Graph (Knoten/Verbindungen), Webseite (normale Darstellung). Plus Haken "Inhalte anzeigen" (blendet Textknoten aus).

### Tag-Filter (tagfilter)
Modul zur Auswahl, welche HTML-Tags in welcher Ansicht dargestellt werden. Alle HTML-Tags thematisch gruppiert (Struktur, Text, Medien, Formulare, Tabellen, Sonstiges), pro Tag 4 Haken (eine pro Ansicht); Gruppen-Haken schalten alle Mitglieder der Gruppe.

### Menü (menue)
Eigenes Modul. Oben in der App gibt es eine Menüzeile mit den Punkten "Fenster" (Switch pro registriertem Modul, inkl. Adressleiste und History) und "Ansicht" (Eintrag "Primärfarbe"). Das ausgeklappte Panel legt sich als Overlay über die Inhalte und wirft einen leichten Schatten.

### store (Persistenz)
Eigenes Modul. Speichert in `block-webbrowser.json` (liegt im Projektverzeichnis, git-ignored): Fensterzustände (Position/Größe/Dock/Sichtbarkeit), History und ein generisches Settings-Key-Value (inkl. zukünftiger Einstellungen). Beim Start werden alle Werte automatisch wiederhergestellt. Aktuell gesetzte Farben: Primärfarbe, Hintergrundfarbe, Textfarbe (über Einstellungen-Fenster änderbar).

### Colorpicker (colorpicker)
Eigenes Modul. Menüpunkt Ansicht → "Primärfarbe" öffnet ein Modal (zentriertes dough-Fenster, nicht andockbar) mit Farbrad (Hue/Sat per Canvas-Klick) und Range-Schieber für die Helligkeit. Die gewählte Primärfarbe wird als Theme-Primary gesetzt und färbt alle aktiven Elemente (Buttons, Griffe, Radio/Checkboxen).
