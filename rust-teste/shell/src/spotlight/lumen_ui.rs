//! Lumen presentation for the Golden Gate theme only.
use super::*;

// Keep the launcher usable in source builds without the optional WacOS symbol pack.
// Prefer the packaged artwork, then draw our own small, DPI-independent outlines.
fn sym(rt: &ID2D1RenderTarget, name: &str, r: RectF, br: &ID2D1SolidColorBrush) -> bool {
    if super::sym(rt, name, r, br) { return true; }
    let scale = (r.right - r.left).min(r.bottom - r.top) / 24.0;
    if scale <= 0.0 { return false; }
    let x = (r.left + r.right) / 2.0 - 12.0 * scale;
    let y = (r.top + r.bottom) / 2.0 - 12.0 * scale;
    let at = |a: f32, b: f32| pt(x + a * scale, y + b * scale);
    let rect = |a: f32, b: f32, c: f32, d: f32| rf(x + a * scale, y + b * scale, x + c * scale, y + d * scale);
    let width = 1.6 * scale;
    unsafe {
        let line = |a, b, c, d| rt.DrawLine(at(a, b), at(c, d), br, width, None);
        match name {
            "magnifyingglass" => {
                rt.DrawEllipse(&ell(at(10.0, 10.0), 6.5 * scale, 6.5 * scale), br, width, None);
                line(15.0, 15.0, 21.0, 21.0);
            }
            "square.grid.2x2" => {
                for a in [3.0, 14.0] {
                    for b in [3.0, 14.0] {
                        rt.DrawRoundedRectangle(&comum::rr(rect(a, b, a + 7.0, b + 7.0), 1.5 * scale, 1.5 * scale), br, width, None);
                    }
                }
            }
            "folder" => {
                for &(a, b, c, d) in &[(3.0, 8.0, 3.0, 20.0), (3.0, 20.0, 21.0, 20.0), (21.0, 20.0, 21.0, 7.0), (21.0, 7.0, 12.0, 7.0), (12.0, 7.0, 9.0, 4.0), (9.0, 4.0, 3.0, 4.0), (3.0, 4.0, 3.0, 8.0), (3.0, 9.0, 21.0, 9.0)] {
                    line(a, b, c, d);
                }
            }
            "slider.horizontal.3" => {
                for (cy, cx) in [(5.0, 9.0), (12.0, 16.0), (19.0, 7.0)] {
                    line(3.0, cy, cx - 2.5, cy);
                    line(cx + 2.5, cy, 21.0, cy);
                    rt.DrawEllipse(&ell(at(cx, cy), 2.5 * scale, 2.5 * scale), br, width, None);
                }
            }
            "rectangle.on.rectangle" => {
                rt.DrawRoundedRectangle(&comum::rr(rect(8.0, 3.0, 21.0, 17.0), scale, scale), br, width, None);
                rt.DrawRoundedRectangle(&comum::rr(rect(3.0, 8.0, 16.0, 22.0), scale, scale), br, width, None);
            }
            "plus.magnifyingglass" => {
                rt.DrawRoundedRectangle(&comum::rr(rect(5.0, 2.0, 19.0, 22.0), 2.0 * scale, 2.0 * scale), br, width, None);
                rt.DrawRectangle(&rect(8.0, 5.0, 16.0, 9.0), br, width, None);
                for a in [8.0, 12.0, 16.0] {
                    for b in [13.0, 18.0] { rt.FillEllipse(&ell(at(a, b), scale, scale), br); }
                }
            }
            "globe" => {
                rt.DrawEllipse(&ell(at(12.0, 12.0), 9.0 * scale, 9.0 * scale), br, width, None);
                rt.DrawEllipse(&ell(at(12.0, 12.0), 4.0 * scale, 9.0 * scale), br, width, None);
                line(3.0, 12.0, 21.0, 12.0);
                line(5.0, 6.0, 19.0, 6.0);
                line(5.0, 18.0, 19.0, 18.0);
            }
            "apple.intelligence" => {
                for &(a, b, c, d) in &[(12.0, 2.0, 15.0, 9.0), (15.0, 9.0, 22.0, 12.0), (22.0, 12.0, 15.0, 15.0), (15.0, 15.0, 12.0, 22.0), (12.0, 22.0, 9.0, 15.0), (9.0, 15.0, 2.0, 12.0), (2.0, 12.0, 9.0, 9.0), (9.0, 9.0, 12.0, 2.0)] {
                    line(a, b, c, d);
                }
            }
            "doc" => {
                for &(a, b, c, d) in &[(5.0, 2.0, 14.0, 2.0), (14.0, 2.0, 20.0, 8.0), (20.0, 8.0, 20.0, 22.0), (20.0, 22.0, 5.0, 22.0), (5.0, 22.0, 5.0, 2.0), (14.0, 2.0, 14.0, 8.0), (14.0, 8.0, 20.0, 8.0)] {
                    line(a, b, c, d);
                }
            }
            _ => return false,
        }
    }
    true
}

unsafe fn draw_icon(rt: &ID2D1RenderTarget, br: &ID2D1SolidColorBrush, r: &Res, bx: RectF, p: &Pal) {
    let symbolic = match r.kind {
        Kind::Calc => Some("plus.magnifyingglass"),
        Kind::Web => Some("globe"),
        Kind::Ai => Some("apple.intelligence"),
        _ => None,
    };
    if let Some(name) = symbolic {
        br.SetColor(&if r.kind == Kind::Ai { col(0.72, 0.52, 1.0, 1.0) } else { p.text2 });
        let inset = (bx.right - bx.left) * 0.12;
        sym(rt, name, rf(bx.left + inset, bx.top + inset, bx.right - inset, bx.bottom - inset), br);
        return;
    }
    super::draw_icon(rt, br, r, bx, p);
    if !matches!(r.kind, Kind::App | Kind::Folder) && icon_for(rt, r).is_none() {
        br.SetColor(&p.text2);
        sym(rt, if r.kind == Kind::Setting { "slider.horizontal.3" } else { "doc" }, bx, br);
    }
}


pub(super) fn metricas() {
    let st = s();
    // Lumen keeps the input capsule independent of the wider applications browser.
    st.w = if st.mode == 1 { 780.0 } else { GG_BAR_W };
    st.field_h = 65.25;
    st.card_h = 64.0;
    st.circ_gap = 8.0;
    st.gg_gap = 12.0;
    st.win_h = st.field_h + 1.0 + st.gg_gap + MAX_LIST_H;
}

pub(super) fn layout() -> f32 {
    let st = s();
    let w_ = st.w;
    let mut y = 8.0;
    let mut x = PAD;
    let mut in_tiles = false;
    // Seven columns adapt to the native browser width, including fractional DPI.
    let gpad = PAD;
    let cell_w = (w_ - 2.0 * PAD) / APP_COLS;
    let cell_h = 102.0;
    let mut col = 0;
    let card_h = st.card_h;
    for r in st.rows.iter_mut() {
        if r.ty == RowType::App {
            if r.sect == 8 && col > 0 {
                col = 0;
                y += cell_h;
            }
            if r.sect == 8 {
                y += 15.0;
            }
            if col == APP_COLS as i32 {
                col = 0;
                y += cell_h;
            }
            r.r = rf(gpad + col as f32 * cell_w, y, gpad + (col + 1) as f32 * cell_w, y + cell_h);
            col += 1;
            continue;
        }
        if col > 0 {
            y += cell_h;
            col = 0;
        }
        if r.ty == RowType::Tile {
            if !in_tiles {
                x = PAD + 4.0;
                in_tiles = true;
            }
            if x + TILE > w_ - PAD {
                x = PAD + 4.0;
                y += TILE + TILE_GAP;
            }
            r.r = rf(x, y, x + TILE, y + TILE);
            x += TILE + TILE_GAP;
            continue;
        }
        if in_tiles {
            y += TILE + TILE_GAP;
            in_tiles = false;
        }
        let h = match r.ty {
            RowType::Mode => 40.0,
            RowType::Head => HEAD_H,
            RowType::Card => card_h,
            _ => 46.5,
        };
        r.r = rf(PAD, y, w_ - PAD, y + h);
        y += h + if r.ty == RowType::Card { 4.0 } else { 0.0 };
    }
    if in_tiles {
        y += TILE + TILE_GAP;
    }
    if col > 0 {
        y += cell_h;
    }
    y + 10.0
}

pub(super) fn panel_h() -> f32 {
    let st = s();
    if st.rows.is_empty() && !has_chips() {
        return st.field_h;
    }
    let lt = list_top();
    lt + (MAX_LIST_H - (lt - st.field_h - 1.0) - footer_h()).min(layout()) + footer_h()
}

pub(super) fn colors() -> Pal {
    // Lumen's dark glass maintains readable text over both light and dark desktops.
    Pal {
        tint: col(0.035, 0.030, 0.040, 0.80),
        text: col(1.0, 1.0, 1.0, 0.96),
        text2: col(1.0, 1.0, 1.0, 0.62),
        sep: col(1.0, 1.0, 1.0, 0.10),
        sel: col(0.36, 0.70, 1.0, 1.0),
        hi: col(1.0, 1.0, 1.0, 0.14),
        card: col(1.0, 1.0, 1.0, 0.055),
        place: col(1.0, 1.0, 1.0, 0.64),
    }
}

pub(super) fn compact() -> bool {
    // Lumen exposes categories in the results surface instead of splitting the input into droplets.
    false
}

pub(super) fn morph_t() -> f32 {
    1.0
}

pub(super) fn mode_name(m: i32) -> String {
    match m {
        1 => tr("Aplicativos"),
        2 => tr("Arquivos"),
        3 => tr("Ações"),
        _ => tr("Pesquisar ou Perguntar"),
    }
}

pub(super) fn tahoe_tint() -> Cor {
    colors().tint
}

pub(super) fn list_top() -> f32 {
    let st = s();
    st.field_h + st.gg_gap + if has_chips() { CHIPS_H } else { 0.0 }
}

pub(super) fn mode_panel() -> bool {
    (1..=3).contains(&s().mode)
}

pub(super) fn chips() -> Vec<String> {
    let st = s();
    if st.mode == 1 {
        (1..launchpad::category_count()).map(launchpad::category_name).collect()
    } else if st.mode == 2 || st.mode == 0 {
        ["Documentos", "Pastas", "Imagens", "Músicas e Filmes", "Outros"].iter().map(|x| tr(x)).collect()
    } else {
        Vec::new()
    }
}

pub(super) fn has_chips() -> bool {
    let st = s();
    (mode_panel() && st.mode != 3) || (st.mode == 0 && !st.query.is_empty())
}

pub(super) fn chip_allows(k: Kind, name: &str) -> bool {
    let st = s();
    // Explicit text scopes override the browsing category and its selected chip.
    if Query::parse(&st.query).scope != Scope::All { return true; }
    let gg_all = st.mode == 0;
    if st.chip == 0 || (!mode_panel() && !gg_all) {
        return true;
    }
    if st.mode == 1 {
        return k != Kind::App || launchpad::category(name) == st.chip;
    }
    if st.mode == 2 || gg_all {
        const KS: [Kind; 6] = [Kind::Other, Kind::Doc, Kind::Folder, Kind::Image, Kind::Media, Kind::Other];
        return st.chip < 6 && k == KS[st.chip as usize];
    }
    true
}

pub(super) fn largura_campo() -> f32 {
    GG_BAR_W
}

pub(super) fn row_at(p: Ponto) -> i32 {
    let st = s();
    if p.y <= list_top() || p.y >= st.h.min(panel_h()) - footer_h() {
        return -1;
    }
    let y = p.y - list_top() + st.scroll_now;
    st.rows.iter().position(|r| (r.res >= 0 || r.ty == RowType::Mode) && p.x >= r.r.left && p.x < r.r.right && y >= r.r.top && y < r.r.bottom).map(|x| x as i32).unwrap_or(-1)
}

pub(super) fn paint() {
    let st = s();
    if !st.visible {
        return;
    }
    let k = sc();
    let (wpx, hpx) = ((st.w * k).round() as i32, (st.win_h * k).round() as i32);
    // desenho dentro do vidro (mesmo quadro que ele); a janela de cima fica vazia, só para o mouse e o teclado
    let mut dc = if st.glass && st.foto.is_none() { backdrop::content_begin(st.back, wpx, hpx, k) } else { None };
    let in_glass = dc.is_some();
    static SWAP_CLEARED: AtomicBool = AtomicBool::new(false);
    if in_glass && !SWAP_CLEARED.swap(true, Ordering::Relaxed) {
        if ui::gpu_begin(&mut st.s, wpx, hpx, k).is_some() {
            ui::gpu_end(&mut st.s);
        }
    }
    if let Some(fp) = st.foto {
        st.s.foto_pos = fp;
    }
    if dc.is_none() {
        dc = ui::gpu_begin(&mut st.s, wpx, hpx, k);
    }
    let Some(dc) = dc else { return };
    let mut pieces: Vec<backdrop::Piece> = Vec::new();
    let (fade, scale) = transition();
    unsafe {
        paint_on(&dc, in_glass, fade, scale, k, &mut pieces);
    }
    if in_glass {
        backdrop::content_end(st.back);
    } else {
        ui::gpu_end(&mut st.s);
    }
    if st.foto.is_some() || !st.glass {
        return;
    }
    // o vidro acompanha: mesma altura, opacidade e escala
    let h = st.h;
    let tint = tahoe_tint();
    // Match the visible capsule and results with independent native glass clips.
    let fpw = st.w.min(GG_BAR_W);
    let fx = (st.w - fpw) / 2.0;
    let mut pcs = vec![backdrop::Piece {
        r: rf(fx * k, 0.0, (fx + fpw) * k, st.field_h * k),
        radius: st.field_h / 2.0 * k,
        ..Default::default()
    }];
    if h > st.field_h + 1.5 {
        pcs.push(backdrop::Piece {
            r: rf(0.0, (st.field_h + st.gg_gap) * k, st.w * k, h * k),
            radius: 30.0 * k,
            ..Default::default()
        });
    }
    backdrop::set_pieces(st.back, st.w * k, h * k, &pcs, tint, 10.0);
    let _ = pieces;
    backdrop::fade(st.back, fade, scale, st.w * k / 2.0, st.field_h * k / 2.0);
}

pub(super) unsafe fn paint_on(dc: &ID2D1DeviceContext, in_glass: bool, fade: f32, scale: f32, _k: f32, _pieces: &mut Vec<backdrop::Piece>) {
    let st = s();
    let rt: ID2D1RenderTarget = dc.cast().unwrap();
    let p = colors();
    let Ok(br) = dc.CreateSolidColorBrush(&p.text, None) else { return };
    let (w_, fh) = (st.w, st.field_h);
    let h = st.h;
    let gg = true;
    let tint = tahoe_tint();
    let mut base = Matrix3x2::default();
    dc.GetTransform(&mut base);
    if !in_glass {
        dc.SetTransform(&mat::mul(&mat::scale(scale, scale, w_ / 2.0, fh / 2.0), &base));
        push_op(dc, fade, None);
    }
    // na foto, o vidro da janela de baixo
    if st.foto.is_some() {
        if gg {
            let fpw = w_.min(GG_BAR_W);
            let fx = (w_ - fpw) / 2.0;
            backdrop::foto_vidro(dc, rf(fx, 0.0, fx + fpw, fh), fh / 2.0, tint);
            if h > fh + 1.5 {
                backdrop::foto_vidro(dc, rf(0.0, fh + st.gg_gap, w_, h), 30.0, tint);
            }
        } else {
            let pw = if liquid::on() { pill_w().max(w_.min(st.pill)) } else { w_ };
            backdrop::foto_vidro(dc, rf(0.0, 0.0, pw, h), spot_r(h), tint);
        }
    }
    // Lumen's input remains one capsule; categories live in the separate surface.
    let pw = w_;
    let dark = true;
    // Golden Gate: a barra é uma cápsula escura e esfumada, com texto branco, centrada quando o painel é mais largo
    let fpw = if gg { w_.min(GG_BAR_W) } else { pw };
    let fx0 = if gg { (w_ - fpw) / 2.0 } else { 0.0 };
    let mut pf = p;
    let mut field_old = Matrix3x2::default();
    dc.GetTransform(&mut field_old);
    if gg {
        pf.text = col(1.0, 1.0, 1.0, 0.96);
        pf.text2 = col(1.0, 1.0, 1.0, 0.62);
        pf.place = col(1.0, 1.0, 1.0, 0.50);
        let bar = rf(fx0, 0.0, fx0 + fpw, fh);
        if let Some(lb) = grad(&rt, pt(0.0, 0.0), pt(0.0, fh), &[(0.0, col(0.0, 0.0, 0.0, 0.88)), (1.0, col(0.10, 0.08, 0.07, 0.62))]) {
            dc.FillRoundedRectangle(&comum::rr(bar, fh / 2.0, fh / 2.0), &lb);
        }
        liquid::rim(&rt, bar, fh / 2.0, true, 0.8, 1.0, -1.0, -1.0);
        if h > fh + 1.5 {
            liquid::rim(&rt, rf(0.0, fh + st.gg_gap, w_, h), 30.0, dark, 0.8, 1.0, -1.0, -1.0);
        }
        dc.SetTransform(&mat::mul(&mat::trans(fx0 + 18.0, 0.0), &field_old));
    }
    // campo
    br.SetColor(&pf.text2);
    if !gg {
        sym(&rt, mode_symbol(st.mode), rf(20.0, fh / 2.0 - 12.0, 44.0, fh / 2.0 + 12.0), &br);
    } else {
        sym(&rt, mode_symbol(st.mode), rf(13.5, fh / 2.0 - 12.0, 37.5, fh / 2.0 + 12.0), &br);
    }
    let field = if gg { rf(52.0, 0.0, fpw - 100.0, fh) } else { rf(56.0, 0.0, fpw - 20.0, fh) };
    thread_local!(static TF_GG: IDWriteTextFormat = {
        let f = ui::fmt(18.0, DWRITE_FONT_WEIGHT_NORMAL);
        unsafe { let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); let _ = comum::cjk::quebrar(&f, DWRITE_WORD_WRAPPING_NO_WRAP); }
        f
    });
    let tf_f = if gg { TF_GG.with(|t| t.clone()) } else { tf(TF_FIELD) };
    st.mic_r = rf(0.0, 0.0, 0.0, 0.0);
    let ouvindo = voz::ouvindo();
    if st.mode != 1 || !st.query.is_empty() || ouvindo {
        // o microfone (contorno) à direita: clique dita a busca
        let (mx, my) = (if gg { fpw - 50.0 - 18.0 } else { fpw - 36.0 }, fh / 2.0);
        let off = if gg { fx0 + 18.0 } else { 0.0 };
        st.mic_r = rf(mx - 18.0 + off, my - 18.0, mx + 18.0 + off, my + 18.0);
        if ouvindo {
            let kk = 0.5 + 0.5 * (anim::now() / 220.0).sin() as f32;
            br.SetColor(&col(1.0, 0.23, 0.19, 0.16 + 0.14 * kk));
            dc.FillEllipse(&ell(pt(mx, my), 15.0 + 3.0 * kk, 15.0 + 3.0 * kk), &br);
        }
        br.SetColor(&if ouvindo { col(1.0, 0.27, 0.23, 1.0) } else { pf.text2 });
        dc.DrawRoundedRectangle(&comum::rr(rf(mx - 4.5, my - 11.0, mx + 4.5, my + 3.0), 4.5, 4.5), &br, 1.6, None);
        if let Ok(pg) = ui::d2d().CreatePathGeometry() {
            if let Ok(sk) = pg.Open() {
                sk.BeginFigure(pt(mx - 8.0, my - 3.0), D2D1_FIGURE_BEGIN_HOLLOW);
                sk.AddArc(&D2D1_ARC_SEGMENT { point: pt(mx + 8.0, my - 3.0), size: D2D_SIZE_F { width: 8.0, height: 8.0 }, rotationAngle: 0.0, sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE, arcSize: D2D1_ARC_SIZE_SMALL });
                sk.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sk.Close();
                dc.DrawGeometry(&pg, &br, 1.6, None);
            }
        }
        dc.DrawLine(pt(mx, my + 5.0), pt(mx, my + 10.0), &br, 1.6, None);
        dc.DrawLine(pt(mx - 4.0, my + 10.5), pt(mx + 4.0, my + 10.5), &br, 1.6, None);
    }
    if st.query.is_empty() {
        text(&rt, &mode_name(st.mode), &tf_f, field, &br, pf.place);
        if (1..=3).contains(&st.mode) && !gg {
            thread_local!(static TF_KEY: IDWriteTextFormat = {
                let f = ui::format(13.0, DWRITE_FONT_WEIGHT_MEDIUM, false, DWRITE_TEXT_ALIGNMENT_TRAILING);
                unsafe { let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); }
                f
            });
            let right = if mode_panel() && st.mode == 1 { w_ - 60.0 } else { fpw - 20.0 };
            text(&rt, &format!("Ctrl {}", st.mode), &TF_KEY.with(|t| t.clone()), rf(right - 90.0, 0.0, right, fh), &br, pf.place);
        }
    } else {
        let tw = ui::text_width(&tf_f, &st.query);
        st.campo_x = field.left + if gg { fx0 + 18.0 } else { 0.0 };
        st.campo_tf = Some(tf_f.clone());
        let selecao = if st.sel_all { Some((0, st.query.chars().count())) } else { st.cur.selecao(&st.query) };
        if let Some((a, b)) = selecao {
            br.SetColor(&col(p.sel.r, p.sel.g, p.sel.b, 0.45));
            dc.FillRectangle(&rf(field.left - 1.0 + largura_ate(&tf_f, &st.query, a), fh / 2.0 - 17.0, field.left + 1.0 + largura_ate(&tf_f, &st.query, b), fh / 2.0 + 17.0), &br);
        }
        text(&rt, &st.query, &tf_f, field, &br, pf.text);
        let no_fim = st.cur.pos(&st.query) == st.query.chars().count();
        // completa o melhor resultado em cinza ("saf" → "ari"), como no Mac
        let mut completou = false;
        if selecao.is_none() && no_fim && st.sel >= 0 && st.rows[st.sel as usize].res >= 0 {
            let r = &st.res[st.rows[st.sel as usize].res as usize];
            let (ln, lq) = (r.name.to_lowercase(), st.query.to_lowercase());
            if !matches!(r.kind, Kind::Web | Kind::Calc | Kind::Ai) && ln.starts_with(&lq) && r.name.chars().count() > st.query.chars().count() {
                let resto: String = r.name.chars().skip(st.query.chars().count()).collect();
                text(&rt, &resto, &tf_f, rf(field.left + tw, 0.0, field.right, fh), &br, pf.place);
                completou = true;
            } else if r.kind == Kind::Calc {
                text(&rt, &format!(" = {}", r.name), &tf_f, rf(field.left + tw, 0.0, field.right, fh), &br, pf.place);
            }
        }
        if st.caret_on && !st.sel_all && !completou {
            let cx = field.left + largura_ate(&tf_f, &st.query, st.cur.pos(&st.query));
            br.SetColor(&p.sel);
            dc.FillRectangle(&rf(cx + 0.5, fh / 2.0 - 16.0, cx + 2.5, fh / 2.0 + 16.0), &br);
        }
    }
    if mode_panel() && st.query.is_empty() && st.mode == 1 {
        // botão ⋯ (grade ou lista)
        let mr = if gg { fpw - 48.0 } else { w_ - 20.0 };
        st.more_r = rf(mr - 30.0, fh / 2.0 - 15.0, mr, fh / 2.0 + 15.0);
        let cx = (st.more_r.left + st.more_r.right) / 2.0;
        br.SetColor(&pf.text2);
        if !gg {
            dc.DrawEllipse(&ell(pt(cx, fh / 2.0), 11.0, 11.0), &br, 1.5, None);
        }
        for kk in -1..=1 {
            dc.FillEllipse(&ell(pt(cx + kk as f32 * 5.0, fh / 2.0), 1.5, 1.5), &br);
        }
        if gg {
            st.more_r.left += fx0 + 18.0;
            st.more_r.right += fx0 + 18.0;
        }
    } else {
        st.more_r = rf(0.0, 0.0, 0.0, 0.0);
    }
    dc.SetTransform(&field_old);
    if h > fh + 1.5 {
        br.SetColor(&p.sep);
        if gg {
        } else if liquid::on() {
            dc.FillRectangle(&rf(20.0, fh, w_ - 20.0, fh + 1.0), &br);
        } else {
            dc.FillRectangle(&rf(0.0, fh, w_, fh + 1.0), &br);
        }
        let lt = list_top();
        layout();
        let lin = anim::ease(((anim::now() - st.list_in) / 240.0).clamp(0.0, 1.0) as f32);
        let gg_in = if gg && st.foto.is_none() { anim::ease(((anim::now() - st.panel_in_at) / 140.0).clamp(0.0, 1.0) as f32) } else { 1.0 };
        let mut list_old = Matrix3x2::default();
        dc.GetTransform(&mut list_old);
        let list_anim = st.foto.is_none() && (lin < 0.999 || gg_in < 0.999);
        if list_anim {
            dc.SetTransform(&mat::mul(&mat::trans(0.0, if gg { 0.0 } else { (1.0 - lin) * 10.0 }), &list_old));
            push_op(dc, (if gg { 1.0 } else { lin }) * gg_in, None);
        }
        if has_chips() {
            // Tahoe: fileira de filtros (categorias / tipos), pílulas de vidro fracas
            let ch_names = chips();
            st.chip_r.clear();
            let cy = fh + st.gg_gap + CHIPS_H / 2.0;
            thread_local!(static TF_CHIP_GG: IDWriteTextFormat = {
                let f = ui::format(12.0, DWRITE_FONT_WEIGHT_NORMAL, false, DWRITE_TEXT_ALIGNMENT_CENTER);
                unsafe { let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); }
                f
            });
            let tfc = if gg { TF_CHIP_GG.with(|t| t.clone()) } else { tf(TF_CHIP) };
            let mut x = if gg { 20.0 } else { PAD + 4.0 };
            for (i, name) in ch_names.iter().enumerate() {
                let tw = ui::text_width(&tfc, name);
                let ch = if gg { 13.0 } else { 12.0 };
                let c = rf(x, cy - ch, x + tw + if gg { 24.0 } else { 26.0 }, cy + ch);
                if c.right > w_ - PAD {
                    break;
                }
                let on = st.chip == i as i32 + 1;
                br.SetColor(&if on {
                    col(p.sel.r, p.sel.g, p.sel.b, 0.85)
                } else if dark {
                    col(1.0, 1.0, 1.0, 0.07)
                } else {
                    col(1.0, 1.0, 1.0, 0.38)
                });
                dc.FillRoundedRectangle(&comum::rr(c, ch, ch), &br);
                if !on {
                    liquid::rim(&rt, c, ch, dark, 0.6, 1.0, -1.0, -1.0);
                }
                text(&rt, name, &tfc, c, &br, if on { col(1.0, 1.0, 1.0, 1.0) } else if gg { p.text } else { p.text2 });
                st.chip_r.push(c);
                x = c.right + 8.0;
            }
        }
        dc.PushAxisAlignedClip(&rf(0.0, lt, w_, (h - footer_h()).max(lt)), D2D1_ANTIALIAS_MODE_ALIASED);
        // macOS 27: o que rola some esmaecendo nos 26 de cima da lista
        let mut edge = false;
        if gg && st.scroll_now > 0.5 {
            if let Some(m) = grad(&rt, pt(0.0, lt), pt(0.0, lt + 26.0), &[(0.0, col(0.0, 0.0, 0.0, 0.0)), (1.0, col(0.0, 0.0, 0.0, 1.0))]) {
                push_op(dc, 1.0, Some(&m.cast().unwrap()));
                edge = true;
            }
        }
        let oy = lt - st.scroll_now;
        // destaque que desliza entre as linhas
        if st.sel >= 0 && st.rows[st.sel as usize].ty == RowType::Row && st.sel_bot > st.sel_top {
            br.SetColor(&if gg {
                if dark {
                    col(1.0, 1.0, 1.0, 0.12)
                } else {
                    col(1.0, 1.0, 1.0, 0.30)
                }
            } else {
                p.hi
            });
            let hr = if gg {
                22f32.min((st.sel_bot - st.sel_top) / 2.0)
            } else if liquid::on() {
                16f32.min((st.sel_bot - st.sel_top) / 2.0)
            } else {
                9.0
            };
            dc.FillRoundedRectangle(&comum::rr(rf(PAD, st.sel_top + oy, w_ - PAD, st.sel_bot + oy), hr, hr), &br);
        }
        for i in 0..st.rows.len() {
            let rw = st.rows[i].clone();
            let mut r = rf(rw.r.left, rw.r.top + oy, rw.r.right, rw.r.bottom + oy);
            if r.bottom < lt || r.top > h {
                continue;
            }
            let sel = i as i32 == st.sel;
            if rw.ty == RowType::Mode {
                // macOS 27: símbolo de 24 a 36 da borda, nome de 17 a 70 e o atalho em cinza à direita
                thread_local!(static TFM: (IDWriteTextFormat, IDWriteTextFormat) = {
                    let a = ui::fmt(14.0, DWRITE_FONT_WEIGHT_NORMAL);
                    let b = ui::format(12.0, DWRITE_FONT_WEIGHT_NORMAL, false, DWRITE_TEXT_ALIGNMENT_TRAILING);
                    unsafe { let _ = a.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); let _ = b.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); }
                    (a, b)
                });
                let (tfm, tfk) = TFM.with(|t| t.clone());
                const NAMES: [&str; 4] = ["Aplicativos", "Arquivos", "Ações", "Área de Transferência"];
                const SYMS: [&str; 4] = ["square.grid.2x2", "folder", "slider.horizontal.3", "rectangle.on.rectangle"];
                let (cy, ix) = ((r.top + r.bottom) / 2.0, r.left + 24.0);
                if sel || inside(&r, st.sp_hover) {
                    br.SetColor(&col(1.0, 1.0, 1.0, 0.10));
                    dc.FillRoundedRectangle(&comum::rr(r, 14.0, 14.0), &br);
                }
                br.SetColor(&p.text);
                sym(&rt, SYMS[rw.sect as usize], rf(ix - 12.0, cy - 11.0, ix + 12.0, cy + 11.0), &br);
                text(&rt, &tr(NAMES[rw.sect as usize]), &tfm, rf(r.left + 58.0, r.top, r.right - 90.0, r.bottom), &br, p.text);
                text(&rt, &format!("Ctrl {}", rw.sect + 1), &tfk, rf(r.right - 140.0, r.top, r.right - 28.0, r.bottom), &br, p.text2);
                continue;
            }
            if rw.ty == RowType::Head {
                text(&rt, &rw.head, &tf(TF_HEAD), rf(r.left + 10.0, r.top + 8.0, r.right - 10.0, r.bottom), &br, p.text2);
                let open = st.more.contains(&rw.sect);
                if rw.sect >= 0 && (open || st.can_more.contains(&rw.sect)) {
                    thread_local!(static TF_MORE: IDWriteTextFormat = ui::format(12.0, DWRITE_FONT_WEIGHT_MEDIUM, false, DWRITE_TEXT_ALIGNMENT_TRAILING));
                    text(&rt, &tr(if open { "Mostrar Menos" } else { "Mostrar Mais" }), &TF_MORE.with(|t| t.clone()), rf(r.left + 10.0, r.top + 8.0, r.right - 10.0, r.bottom), &br, p.text2);
                }
                continue;
            }
            let rs = st.res[rw.res as usize].clone();
            if rw.ty == RowType::App {
                if gg && rw.sect == 8 {
                    br.SetColor(&col(1.0, 1.0, 1.0, 0.24));
                    dc.FillRectangle(&rf(18.5, r.top - 8.0, w_ - 18.5, r.top - 7.0), &br);
                }
                if st.dragging && i as i32 == st.press {
                    continue;
                }
                if let Some(at) = st.cell_at.get(&rs.target) {
                    r = rf(at.x, at.y + oy, at.x + (rw.r.right - rw.r.left), at.y + oy + (rw.r.bottom - rw.r.top));
                }
                let edit = st.edit && can_arrange();
                if sel && !edit && (!gg || st.key_nav) {
                    br.SetColor(&p.hi);
                    dc.FillRoundedRectangle(&comum::rr(rf(r.left + 6.0, r.top + 4.0, r.right - 6.0, r.bottom - 4.0), 16.0, 16.0), &br);
                }
                let cx = (r.left + r.right) / 2.0;
                let (ai, at) = (app_icon(), app_icon_top());
                let ir = rf(cx - ai / 2.0, r.top + at, cx + ai / 2.0, r.top + at + ai);
                let mut b0 = Matrix3x2::default();
                dc.GetTransform(&mut b0);
                if edit {
                    // balança uns 2 graus, cada um no seu ritmo, como no Launchpad
                    let tt = ((anim::now() - st.edit_at) / 1000.0) as f32;
                    let ang = 2.0 * (tt * 6.2832 * 3.4 + i as f32 * 1.7).sin();
                    dc.SetTransform(&mat::mul(&mat::rot(ang, cx, (ir.top + ir.bottom) / 2.0), &b0));
                }
                if icon_for(&rt, &rs).is_none() {
                    request_icon(&rs, 96);
                }
                draw_icon(&rt, &br, &rs, ir, &p);
                if edit {
                    let xc = pt(ir.left + 7.0, ir.top + 7.0);
                    br.SetColor(&col(0.30, 0.30, 0.32, 0.95));
                    dc.FillEllipse(&ell(xc, 10.0, 10.0), &br);
                    br.SetColor(&col(1.0, 1.0, 1.0, 0.95));
                    dc.DrawEllipse(&ell(xc, 10.0, 10.0), &br, 1.2, None);
                    dc.DrawLine(pt(xc.x - 4.0, xc.y - 4.0), pt(xc.x + 4.0, xc.y + 4.0), &br, 1.8, None);
                    dc.DrawLine(pt(xc.x - 4.0, xc.y + 4.0), pt(xc.x + 4.0, xc.y - 4.0), &br, 1.8, None);
                }
                thread_local!(static TF_CELL_GG: IDWriteTextFormat = {
                    let f = ui::format(13.0, DWRITE_FONT_WEIGHT_NORMAL, false, DWRITE_TEXT_ALIGNMENT_CENTER);
                    unsafe {
                        let _ = comum::cjk::quebrar(&f, DWRITE_WORD_WRAPPING_NO_WRAP);
                        let dots = ui::dw().CreateEllipsisTrimmingSign(&f).ok();
                        let t = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                        let _ = f.SetTrimming(&t, dots.as_ref());
                    }
                    f
                });
                let nt = if gg { 78.0 } else { APP_NAME_TOP };
                let tfc = if gg { TF_CELL_GG.with(|t| t.clone()) } else { tf(TF_CELL) };
                text(&rt, &rs.name, &tfc, rf(r.left + 2.0, r.top + nt, r.right - 2.0, r.top + nt + 18.0), &br, p.text);
                if edit {
                    dc.SetTransform(&b0);
                }
                continue;
            }
            if rw.ty == RowType::Row && icon_for(&rt, &rs).is_none() {
                request_icon(&rs, 64);
            }
            if rw.ty == RowType::Tile {
                if let Ok(clip) = ui::d2d().CreateRoundedRectangleGeometry(&comum::rr(r, 10.0, 10.0)) {
                    let lp = D2D1_LAYER_PARAMETERS1 { contentBounds: rf(-1e7, -1e7, 1e7, 1e7), geometricMask: std::mem::ManuallyDrop::new(Some(clip.cast().unwrap())), maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, maskTransform: mat::ident(), opacity: 1.0, opacityBrush: std::mem::ManuallyDrop::new(None), layerOptions: D2D1_LAYER_OPTIONS1_NONE };
                    dc.PushLayer(&lp, None);
                    br.SetColor(&p.card);
                    dc.FillRectangle(&r, &br);
                    draw_icon(&rt, &br, &rs, r, &p);
                    dc.PopLayer();
                }
                if sel {
                    br.SetColor(&p.sel);
                    dc.DrawRoundedRectangle(&comum::rr(rf(r.left - 1.5, r.top - 1.5, r.right + 1.5, r.bottom + 1.5), 11.5, 11.5), &br, 3.0, None);
                }
                continue;
            }
            let card = rw.ty == RowType::Card;
            if card {
                let cr = if liquid::on() { 20.0 } else { 14.0 };
                br.SetColor(&if sel { p.hi } else { p.card });
                dc.FillRoundedRectangle(&comum::rr(r, cr, cr), &br);
                if liquid::on() {
                    liquid::rim(&rt, r, cr, dark, 0.7, 1.0, -1.0, -1.0);
                } else {
                    br.SetColor(&p.sep);
                    dc.DrawRoundedRectangle(&comum::rr(rf(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 0.5), 13.5, 13.5), &br, 1.0, None);
                }
            }
            if gg && !card {
                // macOS 27: ícone de 36, nome de 17 e o tipo · lugar em cinza de 15 embaixo
                thread_local!(static TFG: (IDWriteTextFormat, IDWriteTextFormat) = {
                    let a = ui::fmt(14.0, DWRITE_FONT_WEIGHT_NORMAL);
                    let b = ui::fmt(11.5, DWRITE_FONT_WEIGHT_NORMAL);
                    unsafe { for f in [&a, &b] { let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); let _ = comum::cjk::quebrar(f, DWRITE_WORD_WRAPPING_NO_WRAP); } }
                    (a, b)
                });
                let (tft, tfs) = TFG.with(|t| t.clone());
                let cy2 = (r.top + r.bottom) / 2.0;
                draw_icon(&rt, &br, &rs, rf(r.left + 18.0, cy2 - 15.0, r.left + 48.0, cy2 + 15.0), &p);
                let name = if rs.kind == Kind::Calc { format!("{} = {}", rs.detail, rs.name) } else { rs.name.clone() };
                name_text(&rt, &name, &tft, rf(r.left + 62.0, r.top + 4.0, r.right - 14.0, r.top + 25.0), &br, p.text);
                let kind_name = match rs.kind {
                    Kind::App => "Aplicativo",
                    Kind::Folder => "Pasta",
                    Kind::Doc => "Documento",
                    Kind::Image => "Imagem",
                    Kind::Web => "Pesquisar na Web",
                    _ => "",
                };
                let mut acc = accessory(&rs);
                if rs.kind == Kind::Web {
                    acc.clear();
                }
                let mut sub = if kind_name.is_empty() { String::new() } else { tr(kind_name) };
                if !acc.is_empty() {
                    sub += &format!("{}{acc}", if sub.is_empty() { "" } else { " · " });
                }
                if !sub.is_empty() {
                    text(&rt, &sub, &tfs, rf(r.left + 62.0, r.top + 25.0, r.right - 14.0, r.bottom - 3.0), &br, p.text2);
                }
                continue;
            }
            let ic = if card {
                if liquid::on() {
                    38.0
                } else {
                    40.0
                }
            } else {
                24.0
            };
            let cy = (r.top + r.bottom) / 2.0;
            if card {
                if rs.kind != Kind::App {
                    br.SetColor(&p.hi);
                    dc.FillEllipse(&ell(pt(r.left + 12.0 + ic / 2.0, cy), ic / 2.0, ic / 2.0), &br);
                    draw_icon(&rt, &br, &rs, rf(r.left + 20.0, cy - ic / 2.0 + 8.0, r.left + 12.0 + ic - 8.0, cy + ic / 2.0 - 8.0), &p);
                } else {
                    draw_icon(&rt, &br, &rs, rf(r.left + 12.0, cy - ic / 2.0, r.left + 12.0 + ic, cy + ic / 2.0), &p);
                }
            } else {
                draw_icon(&rt, &br, &rs, rf(r.left + 8.0, cy - ic / 2.0, r.left + 8.0 + ic, cy + ic / 2.0), &p);
            }
            let acc = accessory(&rs);
            let acc_w = if acc.is_empty() { 0.0 } else { 200f32.min(ui::text_width(&tf(TF_SUB), &acc) + 4.0) };
            let tx = r.left + if card { 12.0 + ic + 14.0 } else { 8.0 + ic + 10.0 };
            let name = if rs.kind == Kind::Calc { format!("{} = {}", rs.detail, rs.name) } else { rs.name.clone() };
            name_text(&rt, &name, &tf(if card { TF_TITLE } else { TF_ROW }), rf(tx, r.top, r.right - acc_w - 16.0, r.bottom), &br, p.text);
            if !acc.is_empty() {
                text(&rt, &acc, &tf(TF_SUB), rf(r.right - acc_w - 12.0, r.top, r.right - 12.0, r.bottom), &br, p.text2);
            }
        }
        if st.dragging && st.press >= 0 && (st.press as usize) < st.rows.len() && st.rows[st.press as usize].res >= 0 {
            let kk = app_icon() * 1.12;
            let rs = st.res[st.rows[st.press as usize].res as usize].clone();
            draw_icon(&rt, &br, &rs, rf(st.drag_pt.x - kk / 2.0, st.drag_pt.y - kk / 2.0, st.drag_pt.x + kk / 2.0, st.drag_pt.y + kk / 2.0), &p);
        }
        if edge {
            dc.PopLayer();
        }
        dc.PopAxisAlignedClip();
        if list_anim {
            dc.PopLayer();
            dc.SetTransform(&list_old);
        }
        if h > lt + footer_h() {
            thread_local!(static TF_FOOTER: IDWriteTextFormat = {
                let f = ui::fmt(10.5, DWRITE_FONT_WEIGHT_NORMAL);
                unsafe { let _ = f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER); }
                f
            });
            let top = h - footer_h();
            br.SetColor(&p.sep);
            dc.FillRectangle(&rf(24.0, top, w_ - 24.0, top + 0.5), &br);
            let hint = tr_pick("↑ ↓ navegar   ·   Enter abrir   ·   Esc voltar", "↑ ↓ navigate   ·   Enter open   ·   Esc back");
            text(&rt, &hint, &TF_FOOTER.with(|t| t.clone()), rf(26.0, top, w_ - 26.0, h), &br, p.text2);
        }
    }
    if !in_glass {
        dc.PopLayer();
        dc.SetTransform(&base);
    }
}
