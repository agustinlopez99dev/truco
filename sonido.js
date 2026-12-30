// SONIDO TEMPORAL, solo para probar el juego: voz de la IA y música de fondo.
// Para sacarlo, ver "Sonido de prueba" en el README.
(() => {
  const guardado = clave => { try { return localStorage.getItem(clave) !== 'no'; } catch { return true; } };
  const guardar = (clave, si) => { try { localStorage.setItem(clave, si ? 'si' : 'no'); } catch {} };
  let conVoz = guardado('truco-voz');
  let conMusica = guardado('truco-musica');

  // ---- Voz ----
  const hablar = window.speechSynthesis;
  // Las voces "de juguete" de macOS se entienden mal.
  const DE_JUGUETE = /^(Eddy|Flo|Grandma|Grandpa|Reed|Rocko|Sandy|Shelley)/;
  function voz() {
    const voces = (hablar?.getVoices() || []).filter(v => v.lang.startsWith('es') && !DE_JUGUETE.test(v.name));
    for (const idioma of ['es-AR', 'es-419', 'es-MX', 'es-US']) {
      const v = voces.find(v => v.lang.replace('_', '-') === idioma);
      if (v) return v;
    }
    return voces[0] || null;
  }
  function decir(texto) {
    if (!conVoz || !hablar) return;
    const u = new SpeechSynthesisUtterance(texto);
    u.voice = voz();
    u.lang = u.voice?.lang || 'es-MX';
    u.rate = 1.05;
    hablar.speak(u);
  }

  // Dice lo que la IA cantó desde la última vez; las cartas jugadas no.
  let mano = null, dichos = 0;
  window.sonido = s => {
    if (mano === null) dichos = s.registro.length;   // al abrir la página no repite lo viejo
    else if (s.id !== mano) dichos = 0;
    mano = s.id;
    s.registro.slice(dichos).forEach(r => {
      if (r.de === 1 && !r.texto.startsWith('juega ')) decir(r.texto);
    });
    dichos = s.registro.length;
  };

  // ---- Música: un punteo propio, generado acá mismo ----
  const VOLUMEN = 0.05;
  const PASO = 0.42;   // segundos entre notas
  // Un compás por fila: bajo y tres notas (frecuencias en Hz).
  const LAm = [110.0, 220.0, 261.6, 329.6], SOL = [98.0, 196.0, 246.9, 293.7];
  const FA = [87.3, 174.6, 220.0, 261.6], MI = [82.4, 207.7, 246.9, 329.6];
  const COMPASES = [LAm, LAm, SOL, SOL, FA, FA, MI, MI];
  const DIBUJOS = [[0, 1, 2, 3, 2, 1], [0, 2, 3, 2, 1, 2]];

  let audio = null, salida = null, cuerdas = new Map(), nota = 0, proxima = 0;

  // Cuerda pulsada (Karplus-Strong): un ruido corto que se repite y se va apagando.
  function cuerda(frecuencia) {
    if (!cuerdas.has(frecuencia)) {
      const n = Math.round(audio.sampleRate / frecuencia);
      const buffer = audio.createBuffer(1, audio.sampleRate * 2, audio.sampleRate);
      const d = buffer.getChannelData(0);
      for (let i = 0; i < d.length; i++) d[i] = i < n ? Math.random() * 2 - 1 : 0.498 * (d[i - n] + d[i - n + 1]);
      cuerdas.set(frecuencia, buffer);
    }
    return cuerdas.get(frecuencia);
  }

  function programar() {
    // Mientras habla la IA, la música baja.
    const objetivo = conMusica ? (hablar?.speaking ? VOLUMEN / 4 : VOLUMEN) : 0;
    salida.gain.setTargetAtTime(objetivo, audio.currentTime, 0.15);
    if (!conMusica) return;
    if (proxima < audio.currentTime) proxima = audio.currentTime + 0.1;
    while (proxima < audio.currentTime + 1.5) {
      const compas = Math.floor(nota / 6);
      const acorde = COMPASES[compas % COMPASES.length];
      const fuente = audio.createBufferSource();
      fuente.buffer = cuerda(acorde[DIBUJOS[compas % 2][nota % 6]]);
      fuente.connect(salida);
      fuente.start(proxima);
      proxima += PASO;
      nota++;
    }
  }

  // El navegador solo deja sonar después de un clic o una tecla.
  function arrancar() {
    if (!audio) {
      audio = new AudioContext();
      const suave = audio.createBiquadFilter();
      suave.type = 'lowpass';
      suave.frequency.value = 1800;
      suave.connect(audio.destination);
      salida = audio.createGain();
      salida.gain.value = 0;
      salida.connect(suave);
      setInterval(programar, 200);
    }
    if (audio.state === 'suspended') audio.resume();
  }
  addEventListener('pointerdown', arrancar);
  addEventListener('keydown', arrancar);

  // ---- Botones ----
  function boton(nombre, activo, alCambiar) {
    const b = document.createElement('button');
    const pintar = si => { b.textContent = `${nombre}: ${si ? 'sí' : 'no'}`; b.setAttribute('aria-pressed', si); };
    b.onclick = () => pintar(alCambiar());
    pintar(activo);
    document.getElementById('nueva').before(b, ' ');
  }
  boton('Voz', conVoz, () => {
    conVoz = !conVoz;
    guardar('truco-voz', conVoz);
    if (!conVoz) hablar?.cancel();
    return conVoz;
  });
  boton('Música', conMusica, () => {
    conMusica = !conMusica;
    guardar('truco-musica', conMusica);
    return conMusica;
  });
})();
