// Painel lateral de autorização na hora (C-008, RN-03): motivo sempre; e-mail e senha de Gerente ou
// Proprietário quando quem pede não pode autorizar sozinho. Fica ao lado do conteúdo, sem janela por
// cima da tela (docs/design.md, 6.1).

import type { FormEvent, ReactNode } from 'react';

import { Aviso, Botao, Campo, FocoNoPrimeiroErro } from '@/components/ui';

export interface DadosDaAutorizacao {
    motivo: string;
    email: string;
    senha: string;
}

export function PainelDeAutorizacao({
    titulo,
    descricao,
    pedeAutorizador,
    dados,
    erros,
    mudar,
    confirmar,
    destrutivo = true,
    ocupado,
    desligado,
    aoEnviar,
    aoCancelar,
    cancelar,
    children,
}: {
    titulo: string;
    descricao: string;
    pedeAutorizador: boolean;
    dados: DadosDaAutorizacao;
    erros: Partial<Record<string, string>>;
    mudar: (campo: keyof DadosDaAutorizacao, valor: string) => void;
    confirmar: string;
    destrutivo?: boolean;
    ocupado: boolean;
    /** Sem conexão: a autorização só vale no servidor (RF-23 CA4). */
    desligado: boolean;
    aoEnviar: () => void;
    aoCancelar: () => void;
    cancelar: string;
    children?: ReactNode;
}) {
    const enviar = (evento: FormEvent) => {
        evento.preventDefault();
        aoEnviar();
    };
    const errosDosCampos = Object.fromEntries(
        Object.entries(erros).filter((par): par is [string, string] => typeof par[1] === 'string'),
    );
    return (
        <section aria-label={titulo} className="flex flex-col gap-4 rounded-ui bg-papel p-5 ring-1 ring-linha">
            <header className="flex flex-col gap-1">
                <h2 className="placa text-secao">{titulo}</h2>
                <p className="text-chapa-suave">{descricao}</p>
            </header>
            <form onSubmit={enviar} className="flex flex-col gap-3">
                <FocoNoPrimeiroErro erros={errosDosCampos} />
                {erros.acao && <Aviso tom="erro">{erros.acao}</Aviso>}
                {desligado && <Aviso tom="atencao">Sem internet: a correção só vale com conexão.</Aviso>}
                {children}
                <Campo
                    rotulo="Motivo"
                    value={dados.motivo}
                    onChange={(evento) => mudar('motivo', evento.target.value)}
                    maxLength={200}
                    required
                    erro={erros.motivo}
                />
                {pedeAutorizador && (
                    <>
                        <Campo
                            rotulo="E-mail de quem autoriza"
                            ajuda="Gerente ou Proprietário desta loja, agora."
                            type="email"
                            autoComplete="off"
                            value={dados.email}
                            onChange={(evento) => mudar('email', evento.target.value)}
                            required
                            erro={erros.email}
                        />
                        <Campo
                            rotulo="Senha de quem autoriza"
                            type="password"
                            autoComplete="off"
                            value={dados.senha}
                            onChange={(evento) => mudar('senha', evento.target.value)}
                            required
                            erro={erros.senha}
                        />
                    </>
                )}
                <div className="flex flex-wrap justify-end gap-3 pt-2">
                    <Botao onClick={aoCancelar}>{cancelar}</Botao>
                    <Botao
                        type="submit"
                        variante={destrutivo ? 'confirmar-destrutivo' : 'principal'}
                        disabled={ocupado || desligado}
                    >
                        {confirmar}
                    </Botao>
                </div>
            </form>
        </section>
    );
}
