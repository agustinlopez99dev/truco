// El juego y la IA, fuera del hilo de la pantalla para que no se trabe.
const texto = new TextEncoder(), decodificar = new TextDecoder();
let wasm, ultimo = null;
const cargados = new Set();

const poner = bytes => {
  const en = wasm.truco_reservar(bytes.length);
  new Uint8Array(wasm.memory.buffer, en, bytes.length).set(bytes);
  return [en, bytes.length];
};

async function bajar(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`No se pudo bajar ${url} (${r.status})`);
  return r;
}

async function abrir([yo, ia, mano]) {
  const [codigo, equity] = await Promise.all([bajar('truco.wasm'), bajar('datos/equity.bin')]);
  const env = {
    ahora_ms: () => Date.now(),
    aleatorio: (en, largo) => crypto.getRandomValues(new Uint8Array(wasm.memory.buffer, en, largo)),
  };
  wasm = (await WebAssembly.instantiate(await codigo.arrayBuffer(), { env })).instance.exports;
  wasm.truco_abrir(...poner(new Uint8Array(await equity.arrayBuffer())), yo, ia, mano);
}

// La estrategia del tanteador actual se baja recién cuando la IA la necesita.
async function cargarEstrategia(estado) {
  const [yo, ia] = estado.marcador;
  const [mano, pie] = estado.soyMano ? [yo, ia] : [ia, yo];
  const nombre = `${mano}-${pie}`;
  if (cargados.has(nombre)) return;
  const r = await bajar(`datos/${nombre}.bin.gz`);
  const plano = r.body.pipeThrough(new DecompressionStream('gzip'));
  const bytes = new Uint8Array(await new Response(plano).arrayBuffer());
  if (!wasm.truco_cargar(...poner(bytes), mano, pie)) throw new Error('El archivo de estrategia está dañado');
  cargados.add(nombre);
}

async function atender({ ruta }) {
  if (ruta === '/ia' && ultimo) await cargarEstrategia(ultimo);
  wasm.truco_pedir(...poner(texto.encode(ruta)));
  const respuesta = JSON.parse(decodificar.decode(
    new Uint8Array(wasm.memory.buffer, wasm.truco_resultado(), wasm.truco_resultado_largo())));
  ultimo = respuesta.estado;
  return respuesta;
}

let cola;
onmessage = ({ data }) => {
  if (data.tipo === 'abrir') {
    cola = abrir(data.tanteador);
    return;
  }
  cola = cola.then(async () => postMessage({ id: data.id, ...await atender(data) }))
    .catch(e => {
      postMessage({ id: data.id, error: e.message });
    });
};
