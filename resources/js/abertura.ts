/** Regra de abertura da loja como o PDV recebe: o aparelho confere pelo próprio relógio, sem internet. */
export interface Abertura {
    modo: 'automatica' | 'manual';
    aberta_agora: boolean;
    horarios: { dia: number; abre: string; fecha: string }[];
}

const DIAS: Record<string, number> = { Sun: 0, Mon: 1, Tue: 2, Wed: 3, Thu: 4, Fri: 5, Sat: 6 };

const minutos = (hora: string) => {
    const [h, m] = hora.split(':').map(Number);
    return h * 60 + m;
};

/** Mesma conta do servidor (src/funcionamento.rs, `aberto`), no fuso da loja. Sem horário: aberta. */
export function abertaParaVender(abertura: Abertura | null | undefined, agora = new Date()): boolean {
    if (!abertura) return true;
    if (abertura.modo === 'manual') return abertura.aberta_agora;
    if (abertura.horarios.length === 0) return true;
    const partes = Object.fromEntries(
        new Intl.DateTimeFormat('en-US', {
            timeZone: 'America/Sao_Paulo',
            weekday: 'short',
            hour: '2-digit',
            minute: '2-digit',
            hourCycle: 'h23',
        })
            .formatToParts(agora)
            .map((parte) => [parte.type, parte.value]),
    );
    const dia = DIAS[partes.weekday];
    const minuto = Number(partes.hour) * 60 + Number(partes.minute);
    const ontem = (dia + 6) % 7;
    return abertura.horarios.some((horario) => {
        const [abre, fecha] = [minutos(horario.abre), minutos(horario.fecha)];
        const vira = fecha <= abre;
        const hoje = horario.dia === dia && minuto >= abre && (vira || minuto < fecha);
        return hoje || (vira && horario.dia === ontem && minuto < fecha);
    });
}
