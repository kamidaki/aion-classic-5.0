import os
import sys
import re
from typing import Dict, List, Tuple

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8')

REPO_ROOT = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
PT_DIR = os.path.join(REPO_ROOT, 'Ferramentas e Documentos', 'Client e Coletas', 'Tradução - Português Brasil', 'strings')
EN_DIR = os.path.join(REPO_ROOT, 'Ferramentas e Documentos', 'Client e Coletas', 'Client 5.0 - Dados Extraidos', 'Idioma em Inglês', 'strings')

STRING_PAT = re.compile(r'(<string>\s*<id>(\d+)</id>\s*<name>([^<]+)</name>\s*<body>)(.*?)(</body>)', re.S)

def read_file(path: str) -> Tuple[str, str]:
    with open(path, 'rb') as f:
        raw = f.read()
    if raw[:2] in (b'\xff\xfe', b'\xfe\xff'):
        return raw.decode('utf-16le', errors='replace'), 'utf-16le'
    return raw.decode('utf-8', errors='replace'), 'utf-8'

# 1. Carregar EN
en_strings: Dict[int, str] = {}
for fname in os.listdir(EN_DIR):
    if not fname.endswith('.xml'): continue
    content, _ = read_file(os.path.join(EN_DIR, fname))
    for m in re.finditer(r'<string>\s*<id>(\d+)</id>\s*<name>([^<]+)</name>(?:\s*<body>(.*?)</body>)?', content, re.S):
        sid = int(m.group(1))
        en_strings[sid] = (m.group(3) or '').strip()

VALID_REPETITIONS = {
    'nyerk', 'shugo', 'ha', 'hah', 'haha', 'hahaha', 'he', 'heh', 'hehe', 'hehehe',
    'hi', 'hihi', 'ho', 'hoho', 'hum', 'humm', 'ai', 'ui', 'ou', 'oh', 'la', 'lá',
    'bum', 'pam', 'bang', 'clic', 'tic', 'tac', 'tique', 'taque', 'bla', 'blá',
    'mim', 'não', 'nao', 'já', 'ja', 'bem', 'muito', 'tão', 'tao', 'quase'
}

DUP_PAT = re.compile(r'\b([A-Za-zÀ-ÖØ-öø-ÿ0-9]+)(?:\s+\1\b)+', re.IGNORECASE)

def clean_duplicate_words(text: str) -> str:
    def repl(m):
        w = m.group(1)
        if w.lower() in VALID_REPETITIONS:
            return m.group(0)
        return w
    res = DUP_PAT.sub(repl, text)
    res = DUP_PAT.sub(repl, res)
    return res

DIRECT_REPLACEMENTS = [
    # Máquinas de tradução bizarras
    (r'\brio\s+rio\s+meu\b', 'meu'),
    (r'\bRio\s+rio\s+meu\b', 'Meu'),
    (r'\brio\s+rio\s+minha\b', 'minha'),
    (r'\bRio\s+rio\s+minha\b', 'Minha'),
    (r'\bPorta\s+rio\s+rio\s+segura\b', 'Porta do Cofre'),
    (r'\bporta\s+rio\s+rio\s+segura\b', 'porta do cofre'),
    (r'\bChave\s+rio\s+rio\s+segura\b', 'Chave do Cofre'),
    (r'\bchave\s+rio\s+rio\s+segura\b', 'chave do cofre'),
    (r'\bmais\s+rio\s+rio\s+segura\b', 'mais segura'),
    (r'\brio\s+rio\s+segura\b', 'segura'),
    (r'\brio\s+rio\s+seguro\b', 'seguro'),
    (r'\bRio\s+rio\s+[Gg]anges\b', 'Ganges'),
    (r'\brio\s+rio\s+[Gg]anges\b', 'Ganges'),
    (r'\bRio\s+rio\s+meu\s+lefarista\b', 'Lefarista da Mina'),
    (r'\bO\s+el\s+el\s+santo\b', 'em Sanctum'),
    (r'\bo\s+el\s+el\s+santo\b', 'em Sanctum'),
    (r'\bEl\s+el\s+santo\b', 'Sagrado'),
    (r'\bel\s+el\s+santo\b', 'sagrado'),
    (r'\bAurora\s+polar\s+polar\b', 'Aurora'),
    (r'\baurora\s+polar\s+polar\b', 'aurora'),
    (r'\bAço\s+Aço\b', 'Ancinho de Aço'),
    (r'\baço\s+aço\b', 'Ancinho de Aço'),
    (r'\bdiário\s+de\s+bordo\s+de\s+Ancinho\s+de\s+Aço\b', 'diário de bordo do Ancinho de Aço'),
    (r'\bcapitão\s+de\s+Ancinho\s+de\s+Aço\b', 'capitão do Ancinho de Aço'),
    (r'\bnavio\s+Ancinho\s+de\s+Aço\b', 'navio Ancinho de Aço'),
    (r'\bno\s+Ancinho\s+de\s+Aço\b', 'no Ancinho de Aço'),
    (r'\bconcavidade\'s\s+concavidade\b', 'Fenda de Taloc'),
    
    # "cão raivoso" gerado por erro em "whose character"
    (r'\bcão\s+raivoso\s+nível\s+seja\s+mais\s+de\s+10\s+níveis\s+(?:n\s+)?inferior\s+ao\s+seu\b', 'cujo nível de personagem seja mais de 10 níveis inferior ao seu'),
    (r'\bcão\s+raivoso\s+heroísmo\b', 'cujo heroísmo'),
    (r'\bcão\s+raivoso\s+espírito\b', 'cujo espírito'),

    # General traduzido erroneamente como idéia
    (r'\bVício-\s*idéia\s+de\s+Brigada\b', 'Vice-General de Brigada'),
    (r'\bvício-\s*idéia\s+de\s+brigada\b', 'vice-general de brigada'),
    (r'\b(?:a\s+)?brigada\s+idéia\b', 'o General de Brigada'),
    (r'\bBrigada\s+idéia\b', 'General de Brigada'),
    (r'\bdo\s+idéia\s+de\s+Brigada\b', 'do General de Brigada'),
    (r'\bo\s+idéia\s+do\s+guardião\b', 'o General Guardião'),
    (r'\bCapacete\s+do\s+Guardião\s+idéia\b', 'Elmo do General Guardião'),
    (r'\bEspada\s+do\s+Guardião\s+idéia\b', 'Espada do General Guardião'),
    (r'\bCapacete\s+do\s+idéia\s+Guardião\b', 'Elmo do General Guardião'),
    (r'\bEspada\s+do\s+idéia\s+Guardião\b', 'Espada do General Guardião'),
    (r'\bidéia\s+Guardião\b', 'General Guardião'),
    (r'\bIdéia\s+Guardião\b', 'General Guardião'),
    (r'\bidéia\s+Comerciante\b', 'Comerciante Geral'),
    (r'\bIdéia\s+Comerciante\b', 'Comerciante Geral'),
    (r'\bidéia\s+Elyos\b', 'General Elyos'),
    (r'\bIdéia\s+Elyos\b', 'General Elyos'),
    (r'\bidéia\s+Asmodiano\b', 'General Asmodiano'),
    (r'\bIdéia\s+Asmodiano\b', 'General Asmodiano'),
    (r'\bDranium\s+Batalha\s+idéia\b', 'General de Batalha de Dranium'),

    # Armas com traduções bizarras (Mace -> Mulher, Staff -> Funcionários / Pessoal, Dagger -> dias, etc.)
    (r'^Naga,\s+a\s+mulher$', 'Maça Naga'),
    (r'^Mulher\s+Akarios$', 'Maça de Akarios'),
    (r'^Mulher\s+Mulher$', 'Maça de Morheim'),
    (r'^Mulher\s+resistente\s+antiga$', 'Maça Resistente Antiga'),
    (r'^Minha\s+mulher$', 'Maça Menor'),
    (r'^A\s+mulher\s+de\s+Cheftain\s+Ulagan$', 'Maça do Chefe Ulagan'),
    (r'^Maa\s+do\s+Monstro\s+Espiritual$', 'Maça do Monstro Espiritual'),
    
    (r'^Eltnen\s+dias$', 'Adaga de Eltnen'),
    (r'^Altgard\s+dias$', 'Adaga de Altgard'),
    (r'^Dagaga\s+Dukaki\s+lascada$', 'Adaga Dukaki Lascada'),
    
    (r'^Eltnen\s+GRANDESWORD$', 'Espadão de Eltnen'),
    (r'^Vengence\s+Grandesword$', 'Espadão da Vingança'),
    (r'^GAIA\s+de\s+Gaia$', 'Espadão de Gaia'),

    (r'^Funcionários\s+do\s+Guardião$', 'Cajado do Guardião'),
    (r'^Funcionários\s+do\s+viajante$', 'Cajado do Viajante'),
    (r'^Funcionários\s+de\s+Verteron$', 'Cajado de Verteron'),
    (r'^Funcionários\s+do\s+cultivador$', 'Cajado do Cultivador'),
    (r'^Funcionários\s+do\s+Explorador$', 'Cajado do Explorador'),
    (r'^Funcionários\s+do\s+santuário$', 'Cajado de Sanctum'),
    (r'^Funcionários\s+do\s+Oráculo$', 'Cajado da Profecia'),
    (r'^Funcionários\s+do\s+Arconte$', 'Cajado do Arconte'),
    (r'^Funcionários\s+Altgard$', 'Cajado de Altgard'),
    (r'^Funcionários\s+de\s+Saqueador$', 'Cajado do Saqueador'),
    (r'^Funcionários\s+de\s+Morheim$', 'Cajado de Morheim'),
    (r'^Funcionários\s+do\s+Pandaemonium$', 'Cajado de Pandaemonium'),
    (r'^Funcionários\s+de\s+Telêmaco$', 'Cajado de Telêmaco'),
    (r'^Funcionários\s+de\s+Trajanus$', 'Cajado de Trajano'),
    (r'^Funcionários\s+do\s+Monstro\s+da\s+Alma$', 'Cajado do Monstro da Alma'),
    (r'^Quer\s+funcionários$', 'Cajado Mau'),
    (r'^Funcionários\s+de\s+Athana', 'Cajado de Athana'),
    (r'^Funcionários\s+do\s+santuário\s+reparados$', 'Cajado de Sanctum Reparado'),
    (r'^Reparou\s+a\s+equipe\s+de\s+batalha$', 'Cajado de Batalha Reparado'),

    (r'^Pessoal\s+de\s+Tecoma\s+durável', 'Cajado de Tecoma Durável'),
    (r'^Pessoal\s+da\s+alma$', 'Cajado da Alma'),
    (r'^Pessoal\s+nebuloso$', 'Cajado Nebuloso'),
    (r'^Pessoal\s+avermelhado$', 'Cajado Avermelhado'),
    (r'^Pessoal\s+odioso$', 'Cajado Odioso'),
    (r'^Pessoal\s+oblato$', 'Cajado Oblato'),
    (r'\bpessoal\s+supremo\s+de\s+Siel\b', 'cajado supremo de Siel'),
    (r'\bPessoal\s+supremo\s+de\s+Siel\b', 'Cajado Supremo de Siel'),
    (r'\bum\s+pessoal\s+imbuído\b', 'um cajado imbuído'),
    (r'^Pessoal\s+de\s+região\s+autónoma\s+da\s+madeira\s+acabado$', 'Cajado de Madeira Acabado'),
    (r'^Projeto:\s*Pessoal\s+de\s+região\s+autónoma\s+da\s+madeira\s+acabada$', 'Projeto: Cajado de Madeira Acabado'),

    # Gramática de armas e armaduras da Liga Ouro e Prata (Tac Officer / NCO)
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Marca$', 'Marca do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Marca$', 'Marca do Suboficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Espada$', 'Espada do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Clava$', 'Clava do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Maça$', 'Maça do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Punhal$', 'Punhal do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Punhal\s+de\s+Tático\s+suboficial$', 'Punhal do Suboficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Adaga$', 'Adaga do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Globo$', 'Orbe do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Globo$', 'Orbe do Suboficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Orbe$', 'Orbe do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Grimório$', 'Grimório do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Grimório$', 'Grimório do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Claymore$', 'Espadão do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Claymore$', 'Espadão do Suboficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Espada\s+Grande$', 'Espadão do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Glaive$', 'Alabarda do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Glaive\s+do\s+Tático\s+suboficial$', 'Alabarda do Suboficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Alabarda\s+do\s+Tático\s+suboficial$', 'Alabarda do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Cajado$', 'Cajado do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Cajado\s+do\s+Tático\s+suboficial$', 'Cajado do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Arco$', 'Arco do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Arco$', 'Arco do Suboficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+Escudo$', 'Escudo do Oficial Tático'),
    (r'^Liga\s+Prata\s+-\s+Tático\s+suboficial\'s\s+Escudo$', 'Escudo do Suboficial Tático'),
    
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+divino\s+Manoplas$', 'Manoplas Divinas de Placa do Oficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+divino\s+Placas\s+Grevas$', 'Grevas Divinas de Placa do Oficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+divino\s+Placas\s+Botas$', 'Botas Divinas de Placa do Oficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+divino\s+Couro\s+Sapatos$', 'Sapatos Divinos de Couro do Oficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+divino\s+Tecido\s+Sapatos$', 'Sapatos Divinos de Tecido do Oficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+divino\s+Malha\s+Botas$', 'Botas Divinas de Malha do Oficial Tático'),
    (r'^Liga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\s+divino\s+Malha\s+Manoplas$', 'Manoplas Divinas de Malha do Oficial Tático'),
    
    (r'\bLiga\s+Ouro\s+-\s+do\s+Oficial\s+Tático\b', 'do Oficial Tático'),
    (r'\bLiga\s+Prata\s+-\s+Tático\s+suboficial\'s\b', 'do Suboficial Tático'),
    (r'\bLiga\s+Prata\s+-\s+(?:do\s+)?Tático\s+suboficial\b', 'do Suboficial Tático'),

    # Elementos invertidos
    (r'^Alma\s+Maça$', 'Maça da Alma'),
    (r'^Alma\s+Espada\s+Grande$', 'Espadão da Alma'),
    (r'^Morte\s+Espada\s+Grande$', 'Espadão da Morte'),

    # Materiais antes de tipo de armadura
    (r'\bPlacas\s+Grevas\b', 'Grevas de Placa'),
    (r'\bPlaca\s+Grevas\b', 'Grevas de Placa'),
    (r'\bPlacas\s+Botas\b', 'Botas de Placa'),
    (r'\bPlaca\s+Botas\b', 'Botas de Placa'),
    (r'\bMalha\s+Manoplas\b', 'Manoplas de Malha'),
    (r'\bMalha\s+Calções\b', 'Calções de Malha'),
    (r'\bMalha\s+Botas\b', 'Botas de Malha'),
    (r'\bTecido\s+Calções\b', 'Calções de Tecido'),
    (r'\bTecido\s+Sapatos\b', 'Sapatos de Tecido'),
    (r'\bCouro\s+Sapatos\b', 'Sapatos de Couro'),
    (r'\bCouro\s+Luvas\b', 'Luvas de Couro'),
    (r'\bEspada\s+Grande\b', 'Espadão'),

    # Correção de nós -> nos
    (r'\bnós\s+ranques\b', 'nos ranques'),
    (r'\bnós\s+níveis\b', 'nos níveis'),
    (r'\bnós\s+arredores\b', 'nos arredores'),
    (r'\bnós\s+campos\b', 'nos campos'),

    # Stigmas com números romanos duplicados ou defeituosos
    (r'\bi\s+I\b', 'I'),
    (r'\bii\s+II\b', 'II'),
    (r'\biii\s+III\b', 'III'),
    (r'\biv\s+IV\b', 'IV'),
    (r'\bv\s+V\b', 'V'),
    (r'\bvi\s+VI\b', 'VI'),
    (r'\bIV\s+IV\b', 'IV'),
]

PATENTE_PAT = re.compile(
    r'^(do\s+(?:Comandante\s+de\s+Batalha\s+(?:Guardião|Arconte)|'
    r'Comandante\s+da\s+Legião\s+Condenada|'
    r'Centurião\s+Guardião|Centurião\s+Arconte|'
    r'Oficial\s+Tático|Suboficial\s+Tático|'
    r'Oficial\s+Guardião|Oficial\s+Arconte|'
    r'Centurião|Comandante|Tribuno|Soldado|General|Guardião|Arconte))\s+'
    r'(.+)$',
    re.IGNORECASE
)

ADJ_MAP = {
    'Nobre': ('Nobres', 'Nobre'),
    'Divino': ('Divinas', 'Divina', 'Divinos', 'Divino'),
    'Brilhante': ('Brilhantes', 'Brilhante'),
    'Glorioso': ('Gloriosas', 'Gloriosa', 'Gloriosos', 'Glorioso'),
    'Antigo': ('Antigas', 'Antiga', 'Antigos', 'Antigo'),
    'Especial': ('Especiais', 'Especial'),
    'Lendário': ('Lendárias', 'Lendária', 'Lendários', 'Lendário'),
    'Mítico': ('Míticas', 'Mítica', 'Míticos', 'Mítico'),
    'Resplandecente': ('Resplandecentes', 'Resplandecente'),
}

PLURAL_FEM_NOUNS = {'Botas', 'Luvas', 'Manoplas', 'Calças', 'Ombreiras', 'Grevas', 'Perneiras', 'Braceletes', 'Cotas'}
PLURAL_MASC_NOUNS = {'Sapatos', 'Calções', 'Brincos', 'Anéis'}
SING_FEM_NOUNS = {'Adaga', 'Maça', 'Orbe', 'Lança', 'Túnica', 'Cota', 'Tiara'}
SING_MASC_NOUNS = {'Cajado', 'Arco', 'Escudo', 'Elmo', 'Capuz', 'Anel', 'Colar', 'Cinto', 'Espadão', 'Grimório'}

def refine_string(txt: str) -> str:
    original = txt
    
    # 1. Substituições diretas
    for pattern, repl in DIRECT_REPLACEMENTS:
        txt = re.sub(pattern, repl, txt)

    # 2. Inversão de patente no início
    m_pat = PATENTE_PAT.match(txt)
    if m_pat:
        patente = m_pat.group(1).strip()
        resto = m_pat.group(2).strip()
        for p, r in DIRECT_REPLACEMENTS:
            resto = re.sub(p, r, resto)
        txt = f"{resto} {patente}"

    # 3. Inversão de adjetivo inicial
    words = txt.split(' ', 1)
    if len(words) == 2:
        adj, remainder = words[0], words[1]
        if adj in ADJ_MAP:
            sub_words = remainder.split(' ', 1)
            noun = sub_words[0]
            sub_rest = f" {sub_words[1]}" if len(sub_words) > 1 else ""
            
            if noun in PLURAL_FEM_NOUNS:
                new_adj = ADJ_MAP[adj][0]
                txt = f"{noun} {new_adj}{sub_rest}"
            elif noun in PLURAL_MASC_NOUNS:
                forms = ADJ_MAP[adj]
                new_adj = forms[2] if len(forms) > 2 else forms[0]
                txt = f"{noun} {new_adj}{sub_rest}"
            elif noun in SING_FEM_NOUNS:
                forms = ADJ_MAP[adj]
                new_adj = forms[1] if len(forms) > 1 else forms[0]
                txt = f"{noun} {new_adj}{sub_rest}"
            elif noun in SING_MASC_NOUNS:
                forms = ADJ_MAP[adj]
                new_adj = forms[-1]
                txt = f"{noun} {new_adj}{sub_rest}"

    # 4. Limpeza de palavras duplicadas consecutivas
    txt = clean_duplicate_words(txt)

    # 5. Espaços múltiplos e aparar
    txt = re.sub(r'[ \t]{2,}', ' ', txt).strip()

    # 6. Letra maiúscula no início se for título e começou com espaço
    if txt and txt[0].islower() and original.startswith(' '):
        txt = txt[0].upper() + txt[1:]

    return txt

def apply_refinements(dry_run: bool = True):
    total_refined = 0
    refined_by_file = {}

    for fname in sorted(os.listdir(PT_DIR)):
        if not fname.endswith('.xml'): continue
        fpath = os.path.join(PT_DIR, fname)
        content, enc = read_file(fpath)
        
        file_count = 0
        new_content_pieces = []
        last_end = 0

        for m in STRING_PAT.finditer(content):
            new_content_pieces.append(content[last_end:m.start()])
            prefix = m.group(1)
            sid = int(m.group(2))
            sname = m.group(3)
            body = m.group(4)
            suffix = m.group(5)

            new_body = refine_string(body)
            if new_body != body:
                total_refined += 1
                file_count += 1
                new_content_pieces.append(f"{prefix}{new_body}{suffix}")
            else:
                new_content_pieces.append(m.group(0))
            last_end = m.end()

        new_content_pieces.append(content[last_end:])
        refined_by_file[fname] = file_count

        if not dry_run and file_count > 0:
            final_content = "".join(new_content_pieces)
            if enc == 'utf-16le':
                with open(fpath, 'wb') as fp:
                    fp.write(b'\xff\xfe' + final_content.encode('utf-16le'))
            else:
                with open(fpath, 'w', encoding='utf-8') as fp:
                    fp.write(final_content)

    mode = "SIMULAÇÃO" if dry_run else "APLICAÇÃO REAL"
    print(f"\n=======================================================")
    print(f"REFINAMENTO CONCLUÍDO ({mode})")
    print(f"TOTAL DE STRINGS REFINADAS: {total_refined:,}")
    print(f"=======================================================")
    for fn, cnt in refined_by_file.items():
        if cnt > 0:
            print(f"  {fn}: {cnt:,} strings")

if __name__ == '__main__':
    dry_run = '--aplicar' not in sys.argv
    apply_refinements(dry_run=dry_run)
