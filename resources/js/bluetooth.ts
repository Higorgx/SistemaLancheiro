// Impressora Bluetooth do próprio aparelho, sem app (Chrome no Android e no computador):
// - Bluetooth clássico (SPP) pela Web Serial, Chrome 138+ no Android;
// - Bluetooth de baixa energia (BLE) pela Web Bluetooth.
// iPhone não tem nenhuma das duas: lá a impressão segue pelo agente da loja.
// Os UUIDs BLE são os que as impressoras térmicas genéricas usam, conferidos na lista do
// WebBluetoothReceiptPrinter (Niels Leenheer, licença MIT).

/** Perfil serial (SPP) do Bluetooth clássico. */
const SPP = '00001101-0000-1000-8000-00805f9b34fb';

const SERVICOS_BLE = [
    '000018f0-0000-1000-8000-00805f9b34fb', // genéricas 58 mm (MPT-II, "BlueTooth Printer", Xprinter)
    '49535343-fe7d-4ae5-8fa9-9fafd205e455', // UART transparente ISSC (Epson TM-P, Star)
    'e7810a71-73ae-499d-8c15-faa9aef0c3f2', // genéricas chinesas
    '0000ff00-0000-1000-8000-00805f9b34fb',
];

/** Pedaço de cada escrita: o BLE aceita pouco por vez; a serial, mais. */
const PEDACO_BLE = 100;
const PEDACO_SERIAL = 512;

export interface ConexaoDeImpressora {
    tipo: 'serial' | 'ble';
    nome: string;
    enviar(bytes: Uint8Array): Promise<void>;
    fechar(): Promise<void>;
}

// Tipos mínimos das duas APIs, que o TypeScript ainda não traz.
interface PortaSerial {
    open(opcoes: { baudRate: number }): Promise<void>;
    close(): Promise<void>;
    writable: WritableStream<Uint8Array> | null;
    getInfo(): { bluetoothServiceClassId?: string };
}
interface SerialDoNavegador {
    requestPort(opcoes: {
        filters?: { bluetoothServiceClassId: string }[];
        allowedBluetoothServiceClassIds?: string[];
    }): Promise<PortaSerial>;
}
interface Caracteristica {
    uuid: string;
    properties: { write: boolean; writeWithoutResponse: boolean };
    writeValueWithResponse(dados: BufferSource): Promise<void>;
    writeValueWithoutResponse(dados: BufferSource): Promise<void>;
}
interface DispositivoBle {
    name?: string;
    gatt?: {
        connected: boolean;
        connect(): Promise<{
            getPrimaryServices(): Promise<{ uuid: string; getCharacteristics(): Promise<Caracteristica[]> }[]>;
        }>;
        disconnect(): void;
    };
}
interface BluetoothDoNavegador {
    requestDevice(opcoes: { acceptAllDevices: boolean; optionalServices: string[] }): Promise<DispositivoBle>;
}

const navegador = navigator as Navigator & { serial?: SerialDoNavegador; bluetooth?: BluetoothDoNavegador };

export const temWebSerial = () => 'serial' in navigator;
export const temWebBluetooth = () => 'bluetooth' in navigator;
/** As duas APIs só existem em contexto seguro (HTTPS ou localhost). */
export const contextoSeguro = () => window.isSecureContext;
/**
 * iPhone e iPad: todo navegador lá usa o motor do Safari, que não libera Bluetooth para páginas. O
 * iPad recente se apresenta como Mac, mas tem toque.
 */
export const ehAparelhoApple = () =>
    /iPhone|iPad|iPod/.test(navigator.userAgent) ||
    (navigator.userAgent.includes('Macintosh') && navigator.maxTouchPoints > 1);

/** Pede a impressora pelo Bluetooth clássico (SPP). A velocidade quase nunca importa no Bluetooth. */
export async function conectarSerial(): Promise<ConexaoDeImpressora> {
    if (!navegador.serial) throw new Error('Este navegador não tem Web Serial.');
    const porta = await navegador.serial.requestPort({
        filters: [{ bluetoothServiceClassId: SPP }],
        allowedBluetoothServiceClassIds: [SPP],
    });
    await porta.open({ baudRate: 9600 });
    return {
        tipo: 'serial',
        nome: 'Impressora Bluetooth (serial)',
        async enviar(bytes) {
            const escritor = porta.writable?.getWriter();
            if (!escritor) throw new Error('A porta serial não está aberta.');
            try {
                for (let inicio = 0; inicio < bytes.length; inicio += PEDACO_SERIAL) {
                    await escritor.write(bytes.slice(inicio, inicio + PEDACO_SERIAL));
                }
            } finally {
                escritor.releaseLock();
            }
        },
        fechar: () => porta.close(),
    };
}

/** Pede a impressora pelo BLE e acha a primeira característica que aceita escrita. */
export async function conectarBle(): Promise<ConexaoDeImpressora> {
    if (!navegador.bluetooth) throw new Error('Este navegador não tem Web Bluetooth.');
    const dispositivo = await navegador.bluetooth.requestDevice({
        acceptAllDevices: true,
        optionalServices: SERVICOS_BLE,
    });
    if (!dispositivo.gatt) throw new Error('O aparelho escolhido não aceita conexão BLE.');
    const gatt = dispositivo.gatt;
    const acharEscrita = async () => {
        const servidor = await gatt.connect();
        for (const servico of await servidor.getPrimaryServices()) {
            for (const caracteristica of await servico.getCharacteristics()) {
                if (caracteristica.properties.write || caracteristica.properties.writeWithoutResponse) {
                    return caracteristica;
                }
            }
        }
        throw new Error('A impressora não tem nenhum serviço BLE conhecido para impressão.');
    };
    let escrita = await acharEscrita();
    return {
        tipo: 'ble',
        nome: dispositivo.name ?? 'Impressora Bluetooth (BLE)',
        async enviar(bytes) {
            // Caiu a conexão (impressora desligou ou saiu do alcance): reconecta uma vez.
            if (!gatt.connected) escrita = await acharEscrita();
            for (let inicio = 0; inicio < bytes.length; inicio += PEDACO_BLE) {
                const pedaco = bytes.slice(inicio, inicio + PEDACO_BLE);
                if (escrita.properties.writeWithoutResponse) await escrita.writeValueWithoutResponse(pedaco);
                else await escrita.writeValueWithResponse(pedaco);
            }
        },
        fechar: async () => gatt.disconnect(),
    };
}
