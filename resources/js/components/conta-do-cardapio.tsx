// Conta do cliente no cardápio (D-124): entra pelo celular; quem não tem conta cria com nome e CPF.
// O celular é confirmado pelo código que o cliente manda pelo WhatsApp para a loja (a página
// pergunta a cada 3 s se chegou) ou, com o WhatsApp da loja fora, pelo código do e-mail.

import { useEffect, useState, type FormEvent } from 'react';

import { Aviso, Botao, Campo } from '@/components/ui';
import { tokenCsrf } from '@/fila';

export interface EnderecoSalvo {
    id: number;
    cep: string | null;
    logradouro: string;
    numero: string;
    bairro: string;
    cidade: string;
    referencia: string | null;
}

export interface PedidoDaConta {
    numero: string;
    quando: string;
    total_centavos: number;
    itens: {
        produto_id: number;
        nome: string;
        quantidade: number;
        preco_centavos: number;
        observacao: string;
        inclui: string[];
        escolhas: { opcao_id: number; nome: string }[];
    }[];
}

export interface ClienteDoCardapio {
    nome: string;
    telefone: string;
    enderecos: EnderecoSalvo[];
    /** Últimos pedidos do cardápio e do WhatsApp, para pedir de novo em qualquer aparelho. */
    pedidos: PedidoDaConta[];
}

type Etapa = 'fechada' | 'celular' | 'whatsapp' | 'email';

async function chamar(metodo: string, corpo?: object): Promise<{ ok: boolean; dados: Record<string, unknown> }> {
    const resposta = await fetch(`${window.location.pathname}/acesso`, {
        method: metodo,
        headers: { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': tokenCsrf() },
        body: corpo ? JSON.stringify(corpo) : undefined,
    });
    const dados = (await resposta.json().catch(() => ({}))) as Record<string, unknown>;
    return { ok: resposta.ok, dados };
}

function primeiroErro(dados: Record<string, unknown>): string {
    if (typeof dados.motivo === 'string') return dados.motivo;
    const erros = dados.errors as Record<string, string[] | string> | undefined;
    const primeiro = erros ? Object.values(erros)[0] : undefined;
    return (Array.isArray(primeiro) ? primeiro[0] : primeiro) ?? 'Não deu certo. Tente de novo.';
}

export function ContaDoCardapio({
    cliente,
    aoMudar,
}: {
    cliente: ClienteDoCardapio | null;
    aoMudar: (cliente: ClienteDoCardapio | null) => void;
}) {
    const [etapa, setEtapa] = useState<Etapa>('fechada');
    const [celular, setCelular] = useState('');
    const [nome, setNome] = useState('');
    const [cpf, setCpf] = useState('');
    const [email, setEmail] = useState('');
    const [cadastro, setCadastro] = useState(false);
    const [pedeEmail, setPedeEmail] = useState(false);
    const [link, setLink] = useState('');
    const [codigo, setCodigo] = useState('');
    const [erro, setErro] = useState<string | null>(null);
    const [enviando, setEnviando] = useState(false);

    // Esperando a mensagem do WhatsApp: pergunta ao servidor se o celular foi confirmado.
    useEffect(() => {
        if (etapa !== 'whatsapp') return;
        const vez = setInterval(() => {
            void chamar('GET').then(({ ok, dados }) => {
                if (ok && dados.cliente) {
                    aoMudar(dados.cliente as ClienteDoCardapio);
                    setEtapa('fechada');
                } else if (!ok) {
                    setErro(primeiroErro(dados));
                    setEtapa('celular');
                }
            });
        }, 3000);
        return () => clearInterval(vez);
    }, [etapa, aoMudar]);

    const pedirCodigo = async (evento: FormEvent) => {
        evento.preventDefault();
        setEnviando(true);
        setErro(null);
        const { ok, dados } = await chamar('POST', {
            celular,
            nome: cadastro ? nome : null,
            cpf: cadastro ? cpf : null,
            email: cadastro && email ? email : null,
        });
        setEnviando(false);
        if (!ok) {
            if (dados.cadastro) setCadastro(true);
            if (dados.email) setPedeEmail(true);
            setErro(primeiroErro(dados));
            return;
        }
        if (dados.pelo === 'whatsapp') {
            setLink(String(dados.link));
            setEtapa('whatsapp');
        } else {
            setEtapa('email');
        }
    };

    const conferir = async (evento: FormEvent) => {
        evento.preventDefault();
        setEnviando(true);
        setErro(null);
        const { ok, dados } = await chamar('PUT', { codigo });
        setEnviando(false);
        if (ok && dados.cliente) {
            aoMudar(dados.cliente as ClienteDoCardapio);
            setEtapa('fechada');
        } else setErro(primeiroErro(dados));
    };

    const sair = async () => {
        await chamar('DELETE');
        aoMudar(null);
    };

    if (cliente)
        return (
            <p className="flex flex-wrap items-center justify-between gap-2">
                <span>
                    Olá, <strong>{cliente.nome.split(' ')[0]}</strong>. Seus dados já vêm preenchidos.
                </span>
                <button type="button" onClick={() => void sair()} className="min-h-11 font-semibold underline">
                    Sair da conta
                </button>
            </p>
        );

    if (etapa === 'fechada')
        return (
            <p className="flex flex-wrap items-center justify-between gap-2">
                <span className="text-chapa-suave">Tem conta? Seu endereço já vem preenchido.</span>
                <Botao onClick={() => setEtapa('celular')}>Entrar ou criar conta</Botao>
            </p>
        );

    return (
        <section aria-label="Sua conta" className="flex flex-col gap-3">
            {erro && (
                <Aviso tom="erro">
                    <p>{erro}</p>
                </Aviso>
            )}
            {etapa === 'celular' && (
                <form onSubmit={(evento) => void pedirCodigo(evento)} className="flex flex-col gap-3">
                    <Campo
                        rotulo="Celular com DDD"
                        mascara="telefone"
                        autoComplete="tel"
                        required
                        value={celular}
                        onChange={(evento) => setCelular(evento.target.value)}
                    />
                    {cadastro && (
                        <>
                            <Campo
                                rotulo="Seu nome"
                                autoComplete="name"
                                required
                                maxLength={120}
                                value={nome}
                                onChange={(evento) => setNome(evento.target.value)}
                            />
                            <Campo
                                rotulo="CPF"
                                mascara="documento"
                                maxLength={14}
                                required
                                value={cpf}
                                onChange={(evento) => setCpf(evento.target.value)}
                                ajuda="Um CPF por conta nesta loja."
                            />
                            {pedeEmail && (
                                <Campo
                                    rotulo="E-mail"
                                    type="email"
                                    autoComplete="email"
                                    required
                                    value={email}
                                    onChange={(evento) => setEmail(evento.target.value)}
                                    ajuda="O WhatsApp da loja está fora agora: o código vai por e-mail."
                                />
                            )}
                        </>
                    )}
                    <div className="flex flex-wrap gap-3">
                        <Botao type="submit" variante="principal" disabled={enviando}>
                            {cadastro ? 'Criar conta' : 'Continuar'}
                        </Botao>
                        <Botao onClick={() => setEtapa('fechada')}>Pedir sem conta</Botao>
                    </div>
                </form>
            )}
            {etapa === 'whatsapp' && (
                <div className="flex flex-col gap-3">
                    <p>Para confirmar que o celular é seu, mande o código para a loja pelo WhatsApp.</p>
                    <a
                        href={link}
                        target="_blank"
                        rel="noreferrer"
                        className="pressiona inline-flex min-h-14 items-center justify-center rounded-ui bg-alface px-4 text-produto font-bold text-papel"
                    >
                        Mandar o código pelo WhatsApp
                    </a>
                    <p role="status" className="text-apoio text-chapa-suave">
                        Esperando a mensagem chegar. Volte para esta página depois de enviar.
                    </p>
                    <button type="button" onClick={() => setEtapa('celular')} className="min-h-11 self-start underline">
                        Trocar o celular
                    </button>
                </div>
            )}
            {etapa === 'email' && (
                <form onSubmit={(evento) => void conferir(evento)} className="flex flex-col gap-3">
                    <Campo
                        rotulo="Código do e-mail"
                        inputMode="numeric"
                        autoComplete="one-time-code"
                        maxLength={6}
                        required
                        value={codigo}
                        onChange={(evento) => setCodigo(evento.target.value)}
                        ajuda="Mandamos um código de 6 números para o seu e-mail. Ele vale por 10 minutos."
                    />
                    <Botao type="submit" variante="principal" className="self-start" disabled={enviando}>
                        Entrar
                    </Botao>
                </form>
            )}
        </section>
    );
}
