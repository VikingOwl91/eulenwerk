const REPO_URL = 'https://github.com/VikingOwl91/eulenwerk';

function card(id, title, buildFn) {
  const sec = document.createElement('section');
  sec.className = 'card';
  sec.setAttribute('aria-labelledby', id);
  const h = document.createElement('h2');
  h.id = id;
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
    card('info-about-h', 'Über Eulenwerk', (c) => {
      c.appendChild(
        para(
          'Eulenwerk ist ein früher Prototyp einer freien, browserbasierten Lern-Workbench für bildungsorientierte Programmiersprachen. Der Code läuft lokal im Browser über WebAssembly, ohne Server-Konto und ohne Installation.'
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
    card('info-impressum-h', 'Impressum', (c) => {
      const pre = document.createElement('pre');
      pre.className = 'legal-block';
      pre.textContent = [
        'Angaben gemäß § 5 DDG:',
        '',
        'Christian Nachtigall',
        'Karwendelstr. 21',
        '82061 Neuried',
        'Germany',
        '',
        'Kontakt:',
        'E-Mail: contact@nachtigall.dev',
        '',
        'Verantwortlich für den Inhalt nach § 18 Abs. 2 MStV:',
        'Christian Nachtigall, Anschrift wie oben',
      ].join('\n');
      c.appendChild(pre);
    })
  );
}

function renderDatenschutz(root) {
  root.appendChild(
    card('info-privacy-h', 'Datenschutzhinweise', (c) => {
      c.appendChild(
        para(
          'Verantwortlicher: Christian Nachtigall, Karwendelstr. 21, 82061 Neuried, Germany, E-Mail: contact@nachtigall.dev.'
        )
      );
      c.appendChild(
        para(
          'Verarbeitung im Browser: Eulenwerk führt Programme ausschließlich lokal in deinem Browser (WebAssembly) aus. Es gibt keine Benutzerkonten, keine Analyse-Dienste, keine Tracking-Cookies und keine Übermittlung von Quellcode an den Server.'
        )
      );
      c.appendChild(
        para(
          'Lokale Speicherung: Deine angelegten Projekte werden lokal im Browser in IndexedDB (Datenbank "eulenwerk-db", mit localStorage-Fallback) gespeichert. Die Design-Einstellung (System, Hell, Dunkel) liegt im localStorage unter "eulenwerk.theme". Beides kannst du jederzeit über die Projektliste oder deine Browser-Einstellungen löschen.'
        )
      );
      c.appendChild(
        para(
          'Hosting & Server-Logfiles: Die Anwendung wird unter eulenwerk.nachtigall.dev auf einem VPS bei itsh.dev betrieben. Beim Aufruf der Seite werden technisch notwendige Verbindungsdaten (z. B. IP-Adresse, Zeitpunkt, angeforderte Datei, User-Agent) in Server-Protokollen verarbeitet, um Auslieferung und Sicherheit zu gewährleisten (Art. 6 Abs. 1 lit. f DSGVO).'
        )
      );
      c.appendChild(
        para(
          'Deine Rechte: Du hast nach der DSGVO das Recht auf Auskunft, Berichtigung, Löschung, Einschränkung der Verarbeitung sowie Beschwerde bei einer Datenschutz-Aufsichtsbehörde.'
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
        document.title = 'Über | Eulenwerk';
        renderAbout(wrap);
        setStatus('Über Eulenwerk.');
      } else if (page === 'impressum') {
        document.title = 'Impressum | Eulenwerk';
        renderImpressum(wrap);
        setStatus('Impressum.');
      } else {
        document.title = 'Datenschutz | Eulenwerk';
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
