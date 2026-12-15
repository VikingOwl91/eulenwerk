const REPO_URL = 'https://github.com/VikingOwl91/eulenwerk';

function card(title, buildFn) {
  const sec = document.createElement('section');
  sec.className = 'card';
  const h = document.createElement('h2');
  h.textContent = title;
  sec.appendChild(h);
  buildFn(sec);
  return sec;
}

function para(text) {
  const p = document.createElement('p');
  p.textContent = text;
  return p;
}

function renderAbout(root) {
  root.appendChild(
    card('Über Eulenwerk', (c) => {
      c.appendChild(
        para(
          'Eulenwerk ist eine freie, browserbasierte Lern-Workbench für bildungsorientierte Programmiersprachen. Der Code läuft lokal im Browser über WebAssembly, ohne Server-Konto und ohne Installation.'
        )
      );
      c.appendChild(
        para(
          'Der erste integrierte Sprach-Provider unterstützt EOS 1, EOS 2 und EOS 3 als eigenständige Clean-Room-Implementierung nach öffentlicher Dokumentation.'
        )
      );
      const p = document.createElement('p');
      p.append('Quellcode und Dokumentation (GPL-3.0-or-later): ');
      const a = document.createElement('a');
      a.href = REPO_URL;
      a.target = '_blank';
      a.rel = 'noopener noreferrer';
      a.textContent = REPO_URL;
      p.appendChild(a);
      c.appendChild(p);
    })
  );
}

function renderImpressum(root) {
  root.appendChild(
    card('Impressum', (c) => {
      c.appendChild(
        para(
          'Hinweis: Die folgenden Platzhalter müssen vor einer öffentlichen Bereitstellung durch den Betreiber ausgefüllt und rechtlich geprüft werden.'
        )
      );
      const pre = document.createElement('pre');
      pre.className = 'legal-block';
      pre.textContent = [
        'Angaben gemäß § 5 DDG:',
        '',
        '[Vor- und Nachname / Einrichtung]',
        '[Straße und Hausnummer]',
        '[PLZ Ort]',
        '[Land]',
        '',
        'Kontakt:',
        'E-Mail: [kontakt@beispiel.de]',
        '',
        'Verantwortlich für den Inhalt nach § 18 Abs. 2 MStV:',
        '[Vor- und Nachname, Anschrift wie oben]',
      ].join('\n');
      c.appendChild(pre);
    })
  );
}

function renderDatenschutz(root) {
  root.appendChild(
    card('Datenschutzhinweise', (c) => {
      c.appendChild(
        para(
          'Eulenwerk verarbeitet Programme ausschließlich lokal in deinem Browser (WebAssembly). Es gibt keine Benutzerkonten, keine Analyse-Dienste, keine Tracking-Cookies und keine Übermittlung von Quellcode an einen Server.'
        )
      );
      c.appendChild(
        para(
          'Lokale Speicherung im Browser: Deine angelegten Projekte werden lokal in IndexedDB (Datenbank "eulenwerk-db", mit localStorage-Fallback) gespeichert. Die gewählte Design-Einstellung (System, Hell, Dunkel) liegt im localStorage unter "eulenwerk.theme". Du kannst beides jederzeit über die Projektliste oder die Browser-Einstellungen löschen.'
        )
      );
      c.appendChild(
        para(
          'Hosting-Hinweis (vor Veröffentlichung prüfen): Beim Aufruf über einen öffentlichen Webserver oder Hosting-Anbieter (z. B. GitHub Pages) verarbeitet der jeweilige Hoster technisch notwendige Server-Zugriffsdaten (z. B. IP-Adresse, Zeitpunkt, angeforderte Datei). Angaben zum Verantwortlichen und zum Hoster müssen vor einem öffentlichen Deployment ergänzt werden.'
        )
      );
    })
  );
}

export function createInfoView(rootEl, { setStatus }) {
  return {
    show(page) {
      rootEl.hidden = false;
      rootEl.replaceChildren();

      const wrap = document.createElement('div');
      wrap.className = 'info-wrap';

      const back = document.createElement('a');
      back.href = '#/';
      back.className = 'button';
      back.textContent = 'Zurück zur Startseite';
      wrap.appendChild(back);

      if (page === 'about') {
        renderAbout(wrap);
        setStatus('Über Eulenwerk.');
      } else if (page === 'impressum') {
        renderImpressum(wrap);
        setStatus('Impressum (Platzhalter vor Veröffentlichung ausfüllen).');
      } else {
        renderDatenschutz(wrap);
        setStatus('Datenschutzhinweise.');
      }

      rootEl.appendChild(wrap);
    },
    hide() {
      rootEl.hidden = true;
    },
  };
}
