import json, os, unicodedata
root=os.path.dirname(os.path.abspath(__file__))
refs = {
1: [
 "人気超絶頂!",
 "冒険は新たなステージへ!",
 "センターカラー!!「あかね噺」阿良川志ぐま独演会クライマックス!!",
 "センターカラー!!「キルアオ」殺し屋学園コメディ大人気御礼!!",
 "センターカラー!!「願いのアストロ」異能×アウトロー譚絶好調御礼!!",
 "新連載",
],
2: [
 None,
 "CE CHAPITRE, VOUS EST PROPOSÉ PAR BLUE SOLO ET UNNAMED ERA.",
 "BLUE SOLO @bluesoloscans discord.gg/XN3zX9f",
 "@unnamederateam discord.gg/2VQgbB5NxM UNNAMED ERA",
 "CRÉDITS TRAD CHECK CLEAN EDIT QCHECK",
],
3: [
 "OOOH ! TU L'AS ENFIN FAIT !",
 "IL EST VRAIMENT ÉNORME... C'EST LE GARDIEN DU CHAMP DE FLEURS.",
 "ザ",
 "AVEC ÇA, ON VA POUVOIR TRANQUILLEMENT GRAVIR LA MONTAGNE !",
 "CEUX QUI ONT ÉTÉ BATTUS À MORT VONT POUVOIR REPOSER EN PAIX...",
 "MERCI INFINIMENT...",
 "ICHI !",
 "MAIS NON, C'EST RIEN !",
 "ÇA M'A JUSTE PRIS SIX HEURES !",
 "J'AI BIEN CRU QUE J'ALLAIS HURLER QUAND IL M'A FAIT CACA DESSUS !",
 "ワハハハハ",
 "JE SUIS BIEN CONTENT DE L'AVOIR CAPTURÉ !",
 "Beurk, dégueu...",
 "HM ?",
 "ガラララ…",
],
4: [
 "CE QUE JE SAVAIS...",
 "C'EST QUE C'ÉTAIT LA PREMIÈRE FOIS QUE JE VOYAIS UNE TELLE CRÉATURE.",
 "MÊME SANS LA TOUCHER, RIEN QU'EN LA VOYANT...",
 "JE POUVAIS DIRE...",
 "QU'ELLE ÉTAIT PUISSANTE.",
 "ET...",
 "IL DORMAIT TRANQUILLEMENT...",
 "ET SE SERVAIT D'UN GRAND ARBRE EN GUISE D'OREILLER.",
 "QU'ELLE POUVAIT TRÈS BIEN...",
 "TUER DES ÊTRES HUMAINS.",
],
5: [
 "オオ...",
 "オキラ",
 "?",
 "OOOH ?",
 "C'EST QUOI CES FRINGUES ?",
 "OUAH ! C'EST RESSORTI !!",
 "MAIS... IL EST PASSÉ OÙ... ?",
 "SALE GAMIN...",
 "T'AS PAS INTÉRÊT À BOUGER.",
],
6: [
 "ピコーン",
 "WIGL",
 "OUI ! IL Y EN A PLEINS !",
 "IL Y A TOUTES SORTES DE MAJIKS ICI ! HUM HUM ! HUM HUM !",
 "ET ILS SONT TOUS SUPER FORTS ET FOURBES EN PROIE À CHASSER.",
 "OH !",
 "ACTUELLEMENT, IL Y A 3 185 DIFFÉRENTS MAJIKS DE RECENSÉS.",
 "PARMI CEUX-LÀ, 402 ONT ÉTÉ ACQUIS PAR DES SORCIÈRES.",
 "MAIS CE MONDE REGORGE ENCORE D'INNOMBRABLES MAJIKS ENCORE INCONNUS.",
],
}
page_names={1:"p1 couverture JP (furigana)",2:"p2 crédits FR/EN",3:"p3 dialogue+SFX",4:"p4 petits textes",5:"p5 action/onomatopées",6:"p6 dialogue+petits SFX"}
def norm(s):
    s=unicodedata.normalize('NFKC',s).casefold()
    return ''.join(c for c in s if c.isalnum())
def spacing_norm(s):
    # casefold, collapse whitespace, strip punctuation except apostrophes/hyphens -> tests spacing/case-insensitive content+spacing
    s=unicodedata.normalize('NFKC',s).casefold()
    out=[]
    for c in s:
        if c.isalnum() or c in "'’":
            out.append('’' if c=='’' else c)
        elif c.isspace():
            out.append(' ')
    return ' '.join(''.join(out).split())
def lev(a,b):
    if len(a)<len(b): a,b=b,a
    prev=list(range(len(b)+1))
    for i,ca in enumerate(a,1):
        cur=[i]+[0]*len(b)
        for j,cb in enumerate(b,1):
            cur[j]=min(prev[j]+1,cur[j-1]+1,prev[j-1]+(ca!=cb))
        prev=cur
    return prev[-1]
lines=[]
for engine,file in [('hayai','ocr_hayai.json'),('paddle','ocr_paddle.json')]:
    d=json.load(open(fr'{root}\{file}',encoding='utf-8'))
    lines.append(f"===== {engine} total_ms={d['total_ms']:.0f}")
    tot_edits=tot_ref=tot_blocks=tot_exact=tot_rec=tot_blocks_all=tot_chars=0
    sp_edits=sp_ref=0
    for pg in d['pages']:
        n=pg['page']; rlist=refs[n]; eval_idx=[i for i,r in enumerate(rlist) if r is not None]
        edits=refc=exact=spc=0
        diffs=[]
        for i,r in enumerate(rlist):
            if r is None: continue
            hyp=pg['blocks'][i]['source']
            a=norm(r); h=norm(hyp); ed=lev(a,h); edits+=ed; refc+=len(a)
            if ed==0: exact+=1
            sa=spacing_norm(r); sh=spacing_norm(hyp); spc+=lev(sa,sh); sp_ref+=len(sa)
            if ed: diffs.append((i+1, round(1-ed/max(1,len(a)),2), r, hyp))
        cers=edits/max(1,refc)
        rec=sum(1 for b in pg['blocks'] if b['source'].strip())
        lines.append(f"{page_names[n]:28} blocs {pg['block_count']:2} reconnus {rec:2}/{pg['block_count']:2} chars {pg['characters']:4} | eval {len(eval_idx):2} exacts {exact:2} CER {cers*100:5.1f}%")
        for idx,s,r,h in diffs:
            lines.append(f"    [{idx:02d}] sim={s:.2f} REF={r!r} OCR={h!r}")
        tot_edits+=edits; tot_ref+=refc; sp_edits+=spc; tot_blocks+=len(eval_idx); tot_exact+=exact; tot_rec+=rec; tot_blocks_all+=pg['block_count']; tot_chars+=pg['characters']
    lines.append(f"TOTAL {engine}: blocs {tot_rec}/{tot_blocks_all} ({100*tot_rec/tot_blocks_all:.1f}%) chars {tot_chars} | eval {tot_blocks} blocs, exacts {tot_exact}/{tot_blocks} ({100*tot_exact/tot_blocks:.1f}%), CER contenu {100*tot_edits/tot_ref:.2f}% ({tot_edits}/{tot_ref}), precision contenu {100*(1-tot_edits/tot_ref):.2f}%, CER avec espaces {100*sp_edits/sp_ref:.2f}%")
    lines.append(f"spacing edits {sp_edits}/{sp_ref}")
print('\n'.join(lines))
