import { Aviso } from '@/components/ui';
import { LIMITE_DE_EVENTOS, LIMITE_DE_HORAS, useLimiteSemInternet } from '@/fila';

/** Aviso dos limites sem sincronizar (H60, arquitetura 8.7): em 80% avisa; no limite, o PDV não vende. */
export default function AvisoDeLimite() {
    const { situacao, eventos, horas } = useLimiteSemInternet();
    if (situacao === 'normal') return null;
    const fila = `${eventos} de ${LIMITE_DE_EVENTOS} eventos a sincronizar, ${horas} h de ${LIMITE_DE_HORAS} h sem sincronizar.`;
    return situacao === 'bloqueio' ? (
        <Aviso tom="erro">
            <p className="font-bold">Limite sem sincronizar atingido: novas vendas ficam bloqueadas.</p>
            <p>{fila} Conecte este aparelho à internet; as vendas voltam quando a fila sincronizar.</p>
        </Aviso>
    ) : (
        <Aviso tom="atencao">
            <p className="font-bold">Perto do limite sem sincronizar.</p>
            <p>{fila} No limite, o PDV para de vender até sincronizar.</p>
        </Aviso>
    );
}
