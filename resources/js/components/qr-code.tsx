import { useMemo } from 'react';
import { encode } from 'uqr';

/** QR Code desenhado no aparelho, sem internet: cada módulo escuro vira um quadrado do caminho. */
export function QrCode({ texto, rotulo }: { texto: string; rotulo: string }) {
    const { size, data } = useMemo(() => encode(texto, { ecc: 'M', border: 4 }), [texto]);
    const caminho = data.flatMap((linha, y) => linha.map((escuro, x) => (escuro ? `M${x} ${y}h1v1h-1z` : ''))).join('');
    return (
        <svg
            role="img"
            aria-label={rotulo}
            viewBox={`0 0 ${size} ${size}`}
            shapeRendering="crispEdges"
            className="aspect-square w-full max-w-72 self-center bg-qr-fundo"
        >
            <path d={caminho} className="fill-qr-modulo" />
        </svg>
    );
}
