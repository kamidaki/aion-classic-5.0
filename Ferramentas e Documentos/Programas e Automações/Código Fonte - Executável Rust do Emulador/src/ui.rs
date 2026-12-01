pub const HTML_DASHBOARD: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Aion Classic 5.0 - EMULADOR</title>
    <link rel="icon" type="image/png" href="data:image/png;base64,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">
    <style>
        :root {
            --bg-deep: #060913;
            --bg-surface: #0c1222;
            --bg-card: rgba(16, 24, 45, 0.75);
            --bg-card-hover: rgba(22, 34, 64, 0.9);
            --border-subtle: rgba(255, 255, 255, 0.08);
            --border-focus: rgba(56, 189, 248, 0.4);
            --text-primary: #f8fafc;
            --text-secondary: #94a3b8;
            --text-muted: #64748b;
            --accent-cyan: #38bdf8;
            --accent-blue: #3b82f6;
            --accent-purple: #a855f7;
            --accent-amber: #f59e0b;
            --accent-emerald: #10b981;
            --accent-rose: #f43f5e;
            --accent-danger: #ef4444;
            --radius-sm: 6px;
            --radius-md: 10px;
            --radius-lg: 14px;
            --radius-full: 9999px;
            --font-main: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
            --font-mono: "Cascadia Code", "Consolas", "Fira Code", monospace;
        }

        * { box-sizing: border-box; margin: 0; padding: 0; }
        body {
            background-color: var(--bg-deep);
            color: var(--text-primary);
            font-family: var(--font-main);
            overflow: hidden;
            height: 100vh;
            display: flex;
            flex-direction: column;
            user-select: none;
        }

        /* Scrollbars matching dark theme with cyan accent */
        ::-webkit-scrollbar { width: 6px; height: 6px; }
        ::-webkit-scrollbar-track { background: rgba(10, 16, 31, 0.6); }
        ::-webkit-scrollbar-thumb { background: rgba(56, 189, 248, 0.25); border-radius: 4px; }
        ::-webkit-scrollbar-thumb:hover { background: rgba(56, 189, 248, 0.5); }

        /* SVG icon sizing helper - crisp full 24x24 scaling with zero clipping */
        .svg-icon {
            display: inline-block;
            vertical-align: middle;
            width: 16px;
            height: 16px;
            fill: none;
            stroke: currentColor;
            stroke-width: 2;
            stroke-linecap: round;
            stroke-linejoin: round;
            flex-shrink: 0;
            overflow: visible;
        }
        .svg-icon-sm { width: 14px; height: 14px; }
        .svg-icon-lg { width: 20px; height: 20px; }

        /* Top Header */
        header {
            height: 58px;
            background: rgba(10, 16, 31, 0.98);
            border-bottom: 1px solid var(--border-subtle);
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding: 0 20px;
            z-index: 50;
        }
        .header-brand {
            display: flex;
            align-items: center;
            gap: 12px;
        }
        .brand-logo {
            width: 28px;
            height: 28px;
            border-radius: 6px;
            box-shadow: 0 0 10px rgba(56, 189, 248, 0.4);
            object-fit: contain;
        }
        .brand-title {
            font-size: 1.05rem;
            font-weight: 700;
            letter-spacing: 0.8px;
            background: linear-gradient(90deg, #ffffff, #93c5fd);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
        }
        .brand-tag {
            font-size: 0.68rem;
            font-weight: 700;
            padding: 3px 8px;
            border-radius: var(--radius-full);
            background: rgba(56, 189, 248, 0.12);
            color: var(--accent-cyan);
            border: 1px solid rgba(56, 189, 248, 0.25);
            letter-spacing: 0.5px;
        }
        .header-actions {
            display: flex;
            align-items: center;
            gap: 10px;
        }

        /* Buttons */
        .btn {
            display: inline-flex;
            align-items: center;
            gap: 7px;
            font-size: 0.78rem;
            font-weight: 600;
            padding: 7px 14px;
            border-radius: var(--radius-sm);
            border: 1px solid transparent;
            cursor: pointer;
            transition: all 0.15s ease;
            outline: none;
        }
        .btn:disabled, .btn.disabled {
            opacity: 0.35 !important;
            cursor: not-allowed !important;
            pointer-events: none !important;
            filter: grayscale(0.8) !important;
        }
        .btn-primary {
            background: linear-gradient(135deg, #0284c7, #0369a1);
            color: #ffffff;
            border-color: rgba(56, 189, 248, 0.3);
            box-shadow: 0 2px 8px rgba(2, 132, 199, 0.3);
        }
        .btn-primary:hover:not(:disabled) {
            background: linear-gradient(135deg, #0369a1, #075985);
            box-shadow: 0 4px 14px rgba(2, 132, 199, 0.5);
            transform: translateY(-1px);
        }
        .btn-success {
            background: rgba(16, 185, 129, 0.15);
            color: #34d399;
            border-color: rgba(16, 185, 129, 0.3);
        }
        .btn-success:hover:not(:disabled) {
            background: rgba(16, 185, 129, 0.25);
            color: #6ee7b7;
            transform: translateY(-1px);
        }
        .btn-danger {
            background: rgba(239, 68, 68, 0.15);
            color: #fca5a5;
            border-color: rgba(239, 68, 68, 0.3);
        }
        .btn-danger:hover:not(:disabled) {
            background: rgba(239, 68, 68, 0.25);
            color: #fee2e2;
            border-color: rgba(239, 68, 68, 0.5);
            transform: translateY(-1px);
        }
        .btn-secondary {
            background: rgba(255, 255, 255, 0.05);
            color: var(--text-secondary);
            border-color: var(--border-subtle);
        }
        .btn-secondary:hover:not(:disabled) {
            background: rgba(255, 255, 255, 0.09);
            color: var(--text-primary);
        }
        .btn-compact {
            background: rgba(168, 85, 247, 0.14);
            color: #d8b4fe;
            border-color: rgba(168, 85, 247, 0.35);
        }
        .btn-compact:hover:not(:disabled) {
            background: rgba(168, 85, 247, 0.25);
            color: #f3e8ff;
            transform: translateY(-1px);
        }

        /* Layout Container */
        .app-body {
            display: flex;
            flex: 1;
            height: calc(100vh - 58px);
            overflow: hidden;
        }

        /* Left Sidebar */
        aside {
            width: 230px;
            background: rgba(10, 15, 29, 0.95);
            border-right: 1px solid var(--border-subtle);
            display: flex;
            flex-direction: column;
            justify-content: space-between;
            padding: 16px 10px;
            flex-shrink: 0;
        }
        .nav-list {
            display: flex;
            flex-direction: column;
            gap: 4px;
        }
        .nav-item {
            display: flex;
            align-items: center;
            gap: 10px;
            padding: 9px 12px;
            border-radius: var(--radius-sm);
            color: var(--text-secondary);
            font-size: 0.82rem;
            font-weight: 500;
            cursor: pointer;
            transition: all 0.15s ease;
            text-decoration: none;
        }
        .nav-item:hover {
            color: var(--text-primary);
            background: rgba(255, 255, 255, 0.04);
        }
        .nav-item.active {
            color: var(--accent-cyan);
            background: rgba(56, 189, 248, 0.1);
            font-weight: 600;
            border-left: 3px solid var(--accent-cyan);
            border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
        }

        /* Sidebar Bottom KPIs */
        .side-kpis {
            background: rgba(0, 0, 0, 0.35);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            padding: 12px;
            display: flex;
            flex-direction: column;
            gap: 6px;
            font-size: 0.74rem;
        }
        .side-kpi-row {
            display: flex;
            justify-content: space-between;
            align-items: center;
        }
        .side-kpi-row span { color: var(--text-muted); }
        .side-kpi-row b { font-family: var(--font-mono); color: var(--text-primary); }

        /* Main Content Stage */
        main {
            flex: 1;
            overflow-y: auto;
            overflow-x: hidden;
            padding: 18px 24px;
            display: flex;
            flex-direction: column;
            background: radial-gradient(circle at 85% 10%, rgba(30, 58, 138, 0.15), transparent 40%),
                        radial-gradient(circle at 15% 90%, rgba(16, 185, 129, 0.08), transparent 35%);
        }

        .tab-content { display: none; height: 100%; flex-direction: column; gap: 14px; }
        .tab-content.active { display: flex; }

        /* Header Info Row */
        .stage-header {
            display: flex;
            flex-direction: column;
            gap: 3px;
        }
        .stage-title {
            font-size: 1.25rem;
            font-weight: 700;
            color: #ffffff;
            letter-spacing: 0.3px;
        }
        .stage-subtitle {
            font-size: 0.78rem;
            color: var(--text-muted);
        }

        /* 4 KPI Cards Grid */
        .kpi-grid {
            display: grid;
            grid-template-columns: repeat(4, 1fr);
            gap: 14px;
        }
        .kpi-card {
            background: rgba(16, 24, 45, 0.92);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            padding: 14px 16px;
            display: flex;
            flex-direction: column;
            gap: 4px;
            position: relative;
            overflow: hidden;
        }
        .kpi-card::before {
            content: "";
            position: absolute;
            top: 0; left: 0; right: 0; height: 2px;
            background: linear-gradient(90deg, transparent, var(--border-focus), transparent);
        }
        .kpi-label {
            font-size: 0.7rem;
            text-transform: uppercase;
            font-weight: 600;
            color: var(--text-muted);
            letter-spacing: 0.6px;
        }
        .kpi-value {
            font-size: 1.4rem;
            font-weight: 700;
            font-family: var(--font-mono);
            color: #ffffff;
        }
        .kpi-sub {
            font-size: 0.72rem;
            color: var(--text-muted);
        }

        /* Server Cards Grid */
        .section-label {
            font-size: 0.84rem;
            font-weight: 700;
            text-transform: uppercase;
            letter-spacing: 0.6px;
            color: var(--text-secondary);
            display: flex;
            align-items: center;
            gap: 8px;
        }
        .servers-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(270px, 1fr));
            gap: 14px;
        }
        .server-card {
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            padding: 14px 16px;
            display: flex;
            flex-direction: column;
            gap: 12px;
            transition: all 0.2s ease;
            position: relative;
        }
        .server-card:hover {
            border-color: rgba(255, 255, 255, 0.15);
            background: var(--bg-card-hover);
        }
        .server-card.border-chat { border-top: 3px solid #00CED1; }
        .server-card.border-login { border-top: 3px solid #FFD700; }
        .server-card.border-remake { border-top: 3px solid #10B981; }
        .server-card.border-battleroyale { border-top: 3px solid #F97316; }
        .server-card.border-gameforge { border-top: 3px solid #38BDF8; }

        .sc-head {
            display: flex;
            justify-content: space-between;
            align-items: flex-start;
        }
        .sc-title-group {
            display: flex;
            flex-direction: column;
            gap: 2px;
        }
        .sc-title {
            font-size: 0.92rem;
            font-weight: 700;
            color: #ffffff;
            display: flex;
            align-items: center;
            gap: 6px;
        }
        .sc-tag {
            font-size: 0.68rem;
            font-weight: 800;
            padding: 2px 6px;
            border-radius: 4px;
            background: rgba(255, 255, 255, 0.08);
            color: var(--text-primary);
        }
        .sc-tag-gsid {
            font-size: 0.65rem;
            font-weight: 700;
            padding: 1px 5px;
            border-radius: 4px;
            background: rgba(16, 185, 129, 0.15);
            color: #34d399;
            border: 1px solid rgba(16, 185, 129, 0.3);
        }
        .sc-meta {
            font-size: 0.7rem;
            color: var(--text-muted);
            font-family: var(--font-mono);
        }

        /* Status Badge */
        .status-pill {
            display: inline-flex;
            align-items: center;
            gap: 5px;
            font-size: 0.68rem;
            font-weight: 700;
            text-transform: uppercase;
            letter-spacing: 0.5px;
            padding: 3px 8px;
            border-radius: var(--radius-full);
            background: rgba(255, 255, 255, 0.05);
            color: var(--text-muted);
            border: 1px solid var(--border-subtle);
        }
        .status-dot {
            width: 7px;
            height: 7px;
            border-radius: 50%;
            background: var(--text-muted);
        }
        .status-pill.online {
            background: rgba(16, 185, 129, 0.12);
            color: #34d399;
            border-color: rgba(16, 185, 129, 0.3);
        }
        .status-pill.online .status-dot {
            background: #10b981;
            box-shadow: 0 0 8px #10b981;
        }
        .status-pill.starting {
            background: rgba(245, 158, 11, 0.12);
            color: #fbbf24;
            border-color: rgba(245, 158, 11, 0.3);
        }
        .status-pill.starting .status-dot {
            background: #f59e0b;
            box-shadow: 0 0 8px #f59e0b;
        }
        .status-pill.crashed {
            background: rgba(239, 68, 68, 0.15);
            color: #f87171;
            border-color: rgba(239, 68, 68, 0.35);
        }
        .status-pill.crashed .status-dot {
            background: #ef4444;
            box-shadow: 0 0 8px #ef4444;
        }

        /* Card Metrics Grid */
        .sc-metrics {
            display: grid;
            grid-template-columns: 1fr 1fr;
            gap: 8px 12px;
            padding: 10px;
            background: rgba(0, 0, 0, 0.25);
            border-radius: var(--radius-sm);
        }
        .sc-metric-item {
            display: flex;
            flex-direction: column;
            gap: 2px;
        }
        .sc-metric-label {
            font-size: 0.65rem;
            color: var(--text-muted);
            text-transform: uppercase;
            font-weight: 600;
        }
        .sc-metric-val {
            font-size: 0.85rem;
            font-family: var(--font-mono);
            font-weight: 700;
            color: var(--text-primary);
        }

        /* Card Action Buttons */
        .sc-actions {
            display: grid;
            grid-template-columns: 1fr 1fr 1fr;
            gap: 6px;
        }
        .sc-btn {
            display: flex;
            align-items: center;
            justify-content: center;
            gap: 4px;
            padding: 6px 8px;
            font-size: 0.72rem;
            font-weight: 600;
            border-radius: 4px;
            border: 1px solid transparent;
            cursor: pointer;
            transition: all 0.15s ease;
            outline: none;
        }
        .sc-btn:disabled {
            opacity: 0.3 !important;
            cursor: not-allowed !important;
            pointer-events: none !important;
        }
        .sc-btn-start {
            background: rgba(16, 185, 129, 0.12);
            color: #34d399;
            border-color: rgba(16, 185, 129, 0.3);
        }
        .sc-btn-start:hover:not(:disabled) {
            background: rgba(16, 185, 129, 0.25);
            color: #fff;
        }
        .sc-btn-stop {
            background: rgba(239, 68, 68, 0.12);
            color: #fca5a5;
            border-color: rgba(239, 68, 68, 0.3);
        }
        .sc-btn-stop:hover:not(:disabled) {
            background: rgba(239, 68, 68, 0.25);
            color: #fff;
        }
        .sc-btn-restart {
            background: rgba(245, 158, 11, 0.12);
            color: #fcd34d;
            border-color: rgba(245, 158, 11, 0.3);
        }
        .sc-btn-restart:hover:not(:disabled) {
            background: rgba(245, 158, 11, 0.25);
            color: #fff;
        }

        /* Centralized Terminal Console in Dashboard */
        .dash-terminal-container {
            background: #050811;
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            display: flex;
            flex-direction: column;
            overflow: hidden;
            flex: 1;
            min-height: 290px;
        }
        .term-header {
            height: 38px;
            background: rgba(12, 18, 34, 0.95);
            border-bottom: 1px solid var(--border-subtle);
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding: 0 14px;
        }
        .term-title {
            font-size: 0.74rem;
            font-weight: 700;
            color: var(--text-secondary);
            display: flex;
            align-items: center;
            gap: 8px;
            text-transform: uppercase;
            letter-spacing: 0.5px;
        }
        .term-filters {
            display: flex;
            align-items: center;
            gap: 4px;
        }
        .term-pill {
            padding: 3px 8px;
            border-radius: var(--radius-sm);
            font-size: 0.68rem;
            font-weight: 600;
            color: var(--text-muted);
            cursor: pointer;
            transition: all 0.15s ease;
            background: transparent;
            border: 1px solid transparent;
        }
        .term-pill:hover { color: var(--text-primary); background: rgba(255, 255, 255, 0.04); }
        .term-pill.active {
            background: rgba(56, 189, 248, 0.15);
            color: var(--accent-cyan);
            border-color: rgba(56, 189, 248, 0.3);
        }
        .term-actions {
            display: flex;
            align-items: center;
            gap: 6px;
        }
        .term-action-btn {
            background: transparent;
            border: none;
            color: var(--text-muted);
            cursor: pointer;
            padding: 4px;
            border-radius: 4px;
            display: flex;
            align-items: center;
            justify-content: center;
            transition: all 0.15s ease;
        }
        .term-action-btn:hover { color: var(--text-primary); background: rgba(255, 255, 255, 0.08); }
        .term-action-btn.active { color: var(--accent-cyan); }

        .term-body {
            flex: 1;
            padding: 10px 14px;
            overflow-y: auto;
            font-family: var(--font-mono);
            font-size: 0.76rem;
            line-height: 1.45;
            display: flex;
            flex-direction: column;
            gap: 2px;
        }
        .log-entry {
            display: flex;
            gap: 10px;
            word-break: break-all;
        }
        .log-time { color: #475569; flex-shrink: 0; }
        .log-tag {
            font-weight: 700;
            padding: 0 4px;
            border-radius: 3px;
            font-size: 0.68rem;
            flex-shrink: 0;
        }
        .log-tag-chat { color: #00CED1; }
        .log-tag-login { color: #FFD700; }
        .log-tag-remake { color: #10B981; }
        .log-tag-gameforge { color: #38BDF8; }
        .log-tag-battleroyale { color: #F97316; }
        .log-tag-launcher { color: #A855F7; }

        .log-text { color: #cbd5e1; }
        .log-text.warn { color: #fbbf24; }
        .log-text.error { color: #f87171; font-weight: 600; }
        .log-text.success { color: #34d399; }
        .log-text.info { color: #38bdf8; }

        /* Fibonacci Telemetry & Golden Ratio Chart */
        .fib-container {
            display: flex;
            flex-direction: column;
            gap: 14px;
            flex: 1;
        }
        .fib-chart-card {
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            padding: 16px;
            display: flex;
            flex-direction: column;
            gap: 12px;
        }
        .fib-chart-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
        }
        .fib-levels {
            display: flex;
            gap: 12px;
            font-size: 0.72rem;
            font-family: var(--font-mono);
        }
        .fib-level-dot {
            width: 8px;
            height: 8px;
            border-radius: 50%;
            display: inline-block;
            margin-right: 4px;
        }
        .fib-canvas-wrap {
            height: 180px;
            position: relative;
            width: 100%;
        }
        canvas.fib-canvas {
            width: 100%;
            height: 100%;
            display: block;
        }

        /* Operational Data Cards for Active GameServers */
        .gs-telemetry-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(310px, 1fr));
            gap: 14px;
        }
        .gs-tele-card {
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            padding: 16px;
            display: flex;
            flex-direction: column;
            gap: 12px;
            position: relative;
        }
        .gs-tele-card.card-rm { border-top: 3px solid #10b981; }
        .gs-tele-card.card-gf { border-top: 3px solid #38bdf8; }
        .gs-tele-card.card-br { border-top: 3px solid #f97316; }
        .gs-tele-head {
            display: flex;
            justify-content: space-between;
            align-items: flex-start;
        }
        .gs-tele-title {
            font-size: 0.95rem;
            font-weight: 700;
            color: #fff;
            display: flex;
            align-items: center;
            gap: 6px;
        }
        .gs-tele-table {
            width: 100%;
            border-collapse: collapse;
            font-size: 0.72rem;
        }
        .gs-tele-table td {
            padding: 5px 0;
            border-bottom: 1px solid rgba(255, 255, 255, 0.04);
        }
        .gs-tele-table td.label {
            color: var(--text-muted);
            width: 45%;
        }
        .gs-tele-table td.val {
            color: var(--text-primary);
            font-family: var(--font-mono);
            font-weight: 600;
            text-align: right;
        }

        /* Properties Manager Segregation */
        .prop-wrap {
            display: flex;
            flex-direction: column;
            gap: 12px;
            flex: 1;
            height: 100%;
        }
        .prop-server-tabs {
            display: flex;
            gap: 8px;
            border-bottom: 1px solid var(--border-subtle);
            padding-bottom: 8px;
        }
        .prop-srv-btn {
            padding: 7px 14px;
            border-radius: var(--radius-sm);
            background: rgba(255, 255, 255, 0.04);
            border: 1px solid var(--border-subtle);
            color: var(--text-secondary);
            font-size: 0.78rem;
            font-weight: 600;
            cursor: pointer;
            transition: all 0.15s ease;
        }
        .prop-srv-btn:hover { background: rgba(255, 255, 255, 0.08); color: var(--text-primary); }
        .prop-srv-btn.active {
            background: rgba(56, 189, 248, 0.15);
            border-color: rgba(56, 189, 248, 0.4);
            color: var(--accent-cyan);
        }
        .prop-main-stage {
            display: flex;
            gap: 16px;
            flex: 1;
            height: calc(100% - 48px);
            overflow: hidden;
        }
        .prop-file-list {
            width: 270px;
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            display: flex;
            flex-direction: column;
            flex-shrink: 0;
            overflow: hidden;
        }
        .prop-search-box {
            padding: 10px;
            border-bottom: 1px solid var(--border-subtle);
        }
        .prop-input {
            width: 100%;
            background: rgba(0, 0, 0, 0.3);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-sm);
            color: var(--text-primary);
            font-size: 0.76rem;
            padding: 6px 10px;
            outline: none;
            transition: border 0.15s ease;
        }
        .prop-input:focus { border-color: var(--accent-cyan); }
        .prop-files-scroll {
            flex: 1;
            overflow-y: auto;
            padding: 8px;
            display: flex;
            flex-direction: column;
            gap: 4px;
        }
        .prop-file-item {
            padding: 8px 10px;
            border-radius: var(--radius-sm);
            cursor: pointer;
            transition: all 0.15s ease;
            border: 1px solid transparent;
        }
        .prop-file-item:hover { background: rgba(255, 255, 255, 0.04); }
        .prop-file-item.active {
            background: rgba(56, 189, 248, 0.12);
            border-color: rgba(56, 189, 248, 0.3);
        }
        .prop-file-name { font-size: 0.8rem; font-weight: 600; color: #fff; }
        .prop-file-cat { font-size: 0.68rem; color: var(--text-muted); margin-top: 2px; }

        .prop-editor-pane {
            flex: 1;
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            display: flex;
            flex-direction: column;
            overflow: hidden;
        }
        .prop-editor-top {
            height: 44px;
            background: rgba(12, 18, 34, 0.95);
            border-bottom: 1px solid var(--border-subtle);
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding: 0 16px;
        }
        .prop-editor-scroll {
            flex: 1;
            overflow-y: auto;
            padding: 16px;
            display: flex;
            flex-direction: column;
            gap: 16px;
        }
        .prop-category-block {
            background: rgba(0, 0, 0, 0.25);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            padding: 12px 14px;
            display: flex;
            flex-direction: column;
            gap: 10px;
        }
        .prop-category-title {
            font-size: 0.76rem;
            font-weight: 700;
            color: var(--accent-cyan);
            text-transform: uppercase;
            letter-spacing: 0.5px;
            display: flex;
            align-items: center;
            gap: 6px;
        }
        .prop-row {
            display: grid;
            grid-template-columns: 240px 1fr;
            gap: 12px;
            align-items: center;
            font-size: 0.76rem;
        }
        .prop-key {
            color: var(--text-secondary);
            font-family: var(--font-mono);
            word-break: break-all;
        }
        .prop-val-input {
            background: rgba(0, 0, 0, 0.4);
            border: 1px solid var(--border-subtle);
            border-radius: 4px;
            color: #fff;
            padding: 5px 8px;
            font-family: var(--font-mono);
            font-size: 0.76rem;
            outline: none;
            transition: all 0.15s ease;
        }
        .prop-val-input:focus {
            border-color: var(--accent-cyan);
            box-shadow: 0 0 6px rgba(56, 189, 248, 0.3);
        }

        /* Database Studio & Workbench */
        .db-studio-wrap {
            display: flex;
            flex-direction: column;
            gap: 12px;
            flex: 1;
            height: 100%;
        }
        .db-srv-tabs {
            display: flex;
            gap: 8px;
            border-bottom: 1px solid var(--border-subtle);
            padding-bottom: 8px;
        }
        .db-stage-grid {
            display: flex;
            gap: 16px;
            flex: 1;
            height: calc(100% - 48px);
            overflow: hidden;
        }
        .db-schema-panel {
            width: 250px;
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            display: flex;
            flex-direction: column;
            flex-shrink: 0;
            overflow: hidden;
        }
        .db-tables-list {
            flex: 1;
            overflow-y: auto;
            padding: 8px;
            display: flex;
            flex-direction: column;
            gap: 2px;
        }
        .db-table-item {
            padding: 7px 10px;
            border-radius: var(--radius-sm);
            cursor: pointer;
            display: flex;
            justify-content: space-between;
            align-items: center;
            font-size: 0.76rem;
            color: var(--text-secondary);
            transition: all 0.15s ease;
        }
        .db-table-item:hover { background: rgba(255, 255, 255, 0.04); color: #fff; }
        .db-table-item.active {
            background: rgba(56, 189, 248, 0.12);
            color: var(--accent-cyan);
            font-weight: 600;
        }
        .db-table-cnt {
            font-size: 0.65rem;
            color: var(--text-muted);
            font-family: var(--font-mono);
        }
        .db-data-panel {
            flex: 1;
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            display: flex;
            flex-direction: column;
            overflow: hidden;
        }
        .db-data-top {
            height: 44px;
            background: rgba(12, 18, 34, 0.95);
            border-bottom: 1px solid var(--border-subtle);
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding: 0 16px;
        }
        .db-grid-scroll {
            flex: 1;
            overflow: auto;
        }
        .db-table {
            width: 100%;
            border-collapse: collapse;
            font-size: 0.74rem;
            font-family: var(--font-mono);
        }
        .db-table th {
            background: rgba(10, 16, 31, 0.95);
            position: sticky;
            top: 0;
            padding: 8px 10px;
            text-align: left;
            font-weight: 700;
            color: var(--accent-cyan);
            border-bottom: 1px solid var(--border-subtle);
            white-space: nowrap;
            z-index: 2;
        }
        .db-table td {
            padding: 6px 10px;
            border-bottom: 1px solid rgba(255, 255, 255, 0.04);
            white-space: nowrap;
            max-width: 280px;
            overflow: hidden;
            text-overflow: ellipsis;
        }
        .db-table tr:hover td {
            background: rgba(255, 255, 255, 0.03);
        }
        .db-table td.editable {
            cursor: pointer;
        }
        .db-table td.editable:hover {
            background: rgba(56, 189, 248, 0.1);
            outline: 1px dashed rgba(56, 189, 248, 0.4);
        }
        .db-table td.editing {
            padding: 2px !important;
        }
        .db-cell-input {
            width: 100%;
            background: #020617;
            border: 1px solid var(--accent-cyan);
            color: #fff;
            padding: 4px 6px;
            font-family: var(--font-mono);
            font-size: 0.74rem;
            outline: none;
            border-radius: 3px;
        }
        .db-sql-console {
            height: 120px;
            border-top: 1px solid var(--border-subtle);
            background: rgba(8, 12, 24, 0.95);
            display: flex;
            flex-direction: column;
            padding: 8px 12px;
            gap: 6px;
        }
        .db-sql-textarea {
            flex: 1;
            background: rgba(0, 0, 0, 0.4);
            border: 1px solid var(--border-subtle);
            border-radius: 4px;
            color: #fff;
            font-family: var(--font-mono);
            font-size: 0.75rem;
            padding: 6px 8px;
            resize: none;
            outline: none;
        }

        /* Visual config.json Editor */
        .cfg-editor-wrap {
            display: flex;
            flex-direction: column;
            gap: 14px;
            overflow-y: auto;
            flex: 1;
            padding-right: 4px;
        }
        .cfg-section-card {
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-md);
            padding: 16px;
            display: flex;
            flex-direction: column;
            gap: 12px;
        }
        .cfg-card-title {
            font-size: 0.86rem;
            font-weight: 700;
            color: #fff;
            display: flex;
            align-items: center;
            gap: 8px;
            text-transform: uppercase;
            letter-spacing: 0.5px;
        }
        .cfg-form-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
            gap: 12px;
        }
        .cfg-field {
            display: flex;
            flex-direction: column;
            gap: 4px;
        }
        .cfg-field label {
            font-size: 0.72rem;
            font-weight: 600;
            color: var(--text-secondary);
        }
        .cfg-field input, .cfg-field select {
            background: rgba(0, 0, 0, 0.35);
            border: 1px solid var(--border-subtle);
            border-radius: var(--radius-sm);
            color: #fff;
            padding: 7px 10px;
            font-size: 0.78rem;
            outline: none;
            transition: all 0.15s ease;
        }
        .cfg-field input:focus, .cfg-field select:focus {
            border-color: var(--accent-cyan);
            box-shadow: 0 0 8px rgba(56, 189, 248, 0.3);
        }

        /* Compact Mode Widget Container */
        #compact-widget-container {
            display: none;
            position: fixed;
            top: 0; left: 0; right: 0; bottom: 0;
            background: rgba(8, 14, 28, 0.85) !important;
            backdrop-filter: blur(24px) saturate(180%);
            -webkit-backdrop-filter: blur(24px) saturate(180%);
            border: 1px solid rgba(255, 255, 255, 0.12);
            border-radius: 16px;
            box-shadow: 0 16px 40px rgba(0, 0, 0, 0.6);
            padding: 12px 16px;
            flex-direction: column;
            justify-content: space-between;
            z-index: 9999;
            overflow: hidden;
        }
        body.compact-mode {
            background: transparent !important;
        }
        body.compact-mode #compact-widget-container { display: flex; }
        body.compact-mode header,
        body.compact-mode aside,
        body.compact-mode main { display: none !important; }

        .cw-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            cursor: move;
        }
        .cw-title {
            font-size: 0.85rem;
            font-weight: 700;
            color: #fff;
            display: flex;
            align-items: center;
            gap: 8px;
        }
        .cw-grid {
            display: flex;
            flex-direction: column;
            gap: 6px;
            margin: 8px 0;
        }
        .cw-row {
            background: rgba(0, 0, 0, 0.3);
            border-radius: 6px;
            padding: 5px 8px;
            display: flex;
            justify-content: space-between;
            align-items: center;
            font-size: 0.72rem;
        }
        .cw-server-info {
            display: flex;
            align-items: center;
            gap: 6px;
            font-weight: 600;
            color: #fff;
        }
        .cw-metrics {
            font-family: var(--font-mono);
            color: var(--accent-cyan);
            display: flex;
            gap: 8px;
        }
        .cw-footer {
            border-top: 1px solid rgba(255, 255, 255, 0.08);
            padding-top: 6px;
            display: flex;
            justify-content: space-between;
            font-size: 0.68rem;
            color: var(--text-muted);
        }

        /* Toast notification */
        #toast-msg {
            position: fixed;
            bottom: 24px;
            right: 24px;
            background: rgba(15, 23, 42, 0.95);
            border: 1px solid var(--accent-cyan);
            border-radius: var(--radius-sm);
            padding: 10px 16px;
            font-size: 0.78rem;
            color: #fff;
            display: none;
            align-items: center;
            gap: 8px;
            box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
            z-index: 10000;
        }

        /* Insert Row Modal */
        .modal-overlay {
            position: fixed;
            top: 0; left: 0; right: 0; bottom: 0;
            background: rgba(0, 0, 0, 0.75);
            backdrop-filter: blur(6px);
            display: none;
            align-items: center;
            justify-content: center;
            z-index: 10000;
        }
        .modal-card {
            width: 520px;
            max-height: 85vh;
            background: #0b1120;
            border: 1px solid var(--border-focus);
            border-radius: var(--radius-md);
            display: flex;
            flex-direction: column;
            overflow: hidden;
            box-shadow: 0 20px 50px rgba(0,0,0,0.8);
        }
        .modal-head {
            padding: 12px 16px;
            background: rgba(15, 23, 42, 0.95);
            border-bottom: 1px solid var(--border-subtle);
            display: flex;
            justify-content: space-between;
            align-items: center;
            font-weight: 700;
            font-size: 0.88rem;
        }
        .modal-body {
            padding: 16px;
            overflow-y: auto;
            display: flex;
            flex-direction: column;
            gap: 10px;
        }
        .modal-footer {
            padding: 12px 16px;
            background: rgba(15, 23, 42, 0.95);
            border-top: 1px solid var(--border-subtle);
            display: flex;
            justify-content: flex-end;
            gap: 8px;
        }
    </style>
</head>
<body>
    <!-- SVG Global Symbols (proper viewBox="0 0 24 24" so every icon scales cleanly with zero clipping) -->
    <svg xmlns="http://www.w3.org/2000/svg" style="position:absolute; width:0; height:0; overflow:hidden;" aria-hidden="true">
      <defs>
        <symbol id="icon-play" viewBox="0 0 24 24"><polygon points="5 3 19 12 5 21 5 3"/></symbol>
        <symbol id="icon-stop" viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="2"/></symbol>
        <symbol id="icon-refresh" viewBox="0 0 24 24"><polyline points="23 4 23 10 17 10"/><polyline points="1 20 1 14 7 14"/><path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/></symbol>
        <symbol id="icon-compact" viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/></symbol>
        <symbol id="icon-expand" viewBox="0 0 24 24"><polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" y1="3" x2="14" y2="10"/><line x1="3" y1="21" x2="10" y2="14"/></symbol>
        <symbol id="icon-close" viewBox="0 0 24 24"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></symbol>
        <symbol id="icon-dash" viewBox="0 0 24 24"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/></symbol>
        <symbol id="icon-server" viewBox="0 0 24 24"><rect x="2" y="2" width="20" height="8" rx="2"/><rect x="2" y="14" width="20" height="8" rx="2"/><line x1="6" y1="6" x2="6.01" y2="6"/><line x1="6" y1="18" x2="6.01" y2="18"/></symbol>
        <symbol id="icon-config" viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></symbol>
        <symbol id="icon-db" viewBox="0 0 24 24"><ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M21 12c0 1.66-4 3-9 3s-9-1.34-9-3"/><path d="M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5"/></symbol>
        <symbol id="icon-terminal" viewBox="0 0 24 24"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></symbol>
        <symbol id="icon-network" viewBox="0 0 24 24"><circle cx="12" cy="5" r="3"/><circle cx="5" cy="19" r="3"/><circle cx="19" cy="19" r="3"/><line x1="8.59" y1="13.51" x2="6.41" y2="16.49"/><line x1="15.41" y1="13.51" x2="17.59" y2="16.49"/><line x1="12" y1="8" x2="12" y2="14"/></symbol>
        <symbol id="icon-copy" viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></symbol>
        <symbol id="icon-trash" viewBox="0 0 24 24"><polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></symbol>
        <symbol id="icon-search" viewBox="0 0 24 24"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></symbol>
        <symbol id="icon-download" viewBox="0 0 24 24"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></symbol>
        <symbol id="icon-check" viewBox="0 0 24 24"><polyline points="20 6 9 17 4 12"/></symbol>
        <symbol id="icon-save" viewBox="0 0 24 24"><path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/></symbol>
        <symbol id="icon-activity" viewBox="0 0 24 24"><polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/></symbol>
        <symbol id="icon-plus" viewBox="0 0 24 24"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></symbol>
        <symbol id="icon-chevron-down" viewBox="0 0 24 24"><polyline points="6 9 12 15 18 9"/></symbol>
      </defs>
    </svg>

    <!-- Header -->
    <header>
        <div class="header-brand">
            <img class="brand-logo" src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAYAAACqaXHeAAAamklEQVR42u16aZidVZXuu/b+vjMPNc+VKiqVoTICIQRlCAjaytAgkKiIE+18u69y9Qp2KyEg4u2+2u1Ee231obVtsEK3EzIjiRI0EELIPJCkqlLjqaozf+eb9t7r/qhoc/sqJoo+/SPv8+xzfpzvPN9e717TXmsBp3Eap3Eap3Eap/Eqgk6sP9bz/0XBTOsGB+VvFHDDBoF16+S6dYNy3eCg3LBhg2BmAhFABCICCQIzEzPLly0B5v/65Ay+TPDzPj8Yr7/wDd1Yt06u3bDBIqLfdfoSgHhlbueI2bBhg3i19279oeo+yCzWE+lVt9ySbWnteveRn/7LLf7wob+nnw/93Za5Z2wsv6Qv2pjpTWXTy9MtjUuy9dmmumQs2ZBM2G11aVGfTqEllVAd9Wk/nUiV80V/QpadXSNBuP8Td//9cSIaAaBPkCHWb9pEm9av16+Wvf5e2LBhg9h4xx0GzPjqL7dfs/3F5+/ZfN/97cc2P3UrgK9ixdoz6xd0Xdbe3n5VJpNalM6kkxoE3xgwMWxpIRqJIGpZkLZEVEokLGBhWyOWdPWit74eOtRICjE7Mpvfe+Dw/h9+9b7Bxw58//t7fkUE3X47sHGj+ZMTsG5wUJ44gfj9+/bc/YvNP//IvZ+568XS+OhHzrj5U93tCeuvuprT57Z2dqHiBXBKFbhBaBwvMMpoti2bE7EopADFbBvxaJQrtRoxG4ANJeNJNKeT1J7JiL7mRlraMw+N6TTy0+O1rXv2PPztzdv/afPffvbR/7SXPw0Bg4ODcv369fqqm2/tf/0N135ny4M/Oe/fNm78ZvM1b3no2nes/0hbKnGRChyMjM/wcK5kHMehhroUUqmUKTmudLyApGXDaI1QhYhGo0jEE4hFLDRlkuhvyqAtmdSur2naqQlm5pgkTidi3NfWKge6unBwdAQP7tj9gwce3HxbbtO9u5n5hKsh/qMS8Cu2b9pw17KV11z+4OA/fbNn6z1fuev2xx93GjOpTzmum3hh7z51ZHxK1EKIBV2taMqm9GSxIseniyiM56BCvc8odRiE49FE2laKpyAMBIszQPYZnZ2NS89fubD+0oE+pC1L7xkbE7NOjTSASqg5mciYhd3dFE/Y4qfbn688s333ndv/1x3/mwDmDRvEqZoEnYrN33HHRvP2uz7f//rrr3r0nn/4Uu+2e75yz3f37WrQhm946rmd2Hd02ATKF/XZDM7qn8/Hp2d4//EpUcrN5MNC+f4gX/43NTP9Qmn30xUAZvWHPzHANVXefu8XjgOQra2tsdr8i7o6Vsz/s77e9g9de/6qxWv7e7BrZMTszU2LgAVYRuHZKaTqGnVL2pajk+PY+vTWH+34ytff50wdzWHdOolNm07aJOTJxvjNF19MX/z21sytd338ke89+OPFT37pa8/9+8F9/bly6bIfPvWMOToyBikgWurSWNnXw88fHaW9h46RNzb9rfy2F/8i//SD33aHDowkupvtxoXnNaqGrmSqsbkt29Hcl6tStWXF6mwlmRHVl36ZTw37z6268frotzf94IeRaOycay84N1XxXD1SqAgjJSgShxNNiZyIc6qpRdd1dg1YHe1vckszjzhPPJ7Hhg0CW7bwqxYGeRMErSf98At7v7R3enzFD774j+X7f/bUwNDsbPrHj202jhsIOxpBOkJY0t3OT+7cQ7OT+XI4kvvA+OMP3N+z9l0xyiYaOfQFpVJR2LF4Kqo4kkjGs53dA67j73GnjqjuFfPTzvS0f8UDt765LpumI9/4h69+6tkXtkjCN2668vVriiHrXZN5GUtYEELCWEQ5Iiva1KLmX3blMi3tn1SOHr3UvfPOiZM1B3EyTo/Wk77zvh+9I2xKvfPzn/28uvtzdycrETv96NbnuVj1hCDAImBxzzzevOsgz07mSzNP77xm/PEHBtF/bmZ4yz9bddlkNJltTJJIJyldV5fsW9hRKIWyZ8nA2jd//H9cff5N71kdqe9uQXRRfbq+6bzdz764Jd2xuvHPU/OHP3nd1W/+7sNbt1y0ZJlsqctq1zAMEYwBbNYg5VrJlFT9b7hi4KxP3PkdNsZet3TpSaXYv8MEmAYHl/J39400v339lZu27NqVbog3iaUXv1Y8tXM/pqYLxNqH6wVY0deNgyNjPD6RExeuee2WS9/x1tqeoxVv+SVre1Zef2Pv8/c9Wkr3LWpKt7S1ROKZbF1HxxkzkyW98uJzLpSJxHzPN/a8lQNnnnnFG/rq6rON37rxw480r1mTPG6qsQuXnFX66mdu+/F5b/zzP+vr62l7qegajiaIojYYBgIMYiUgoaLz+vqjdU3WEx/98BPrBgflvk2b+PcmgPl2SUTm7i984UOiLnH9YzsOme6lA2KiVMHEdAE1r4bA99GSicKS0uzYvV/IYuW21Rddts1x3bWXX3/V0mq+tN9kUme+5sb1bxgdmS0mGhq7rHiqPtPVPt/RVmLFOQvPct3QP7Tn+KHpiVL5govPvuG5LbsfmvUjXjQSs8KaH+QCL/KahrbCA8dGXrjwnJVv4WTSKhgJRCxiMgjBYGawCYjsqOFk9jwOwp8+fedtIxs2bBBbXsEfvBIBdMcdd5jsBVfUv2395fc+OzSecaWNVDxGruvjWG4a0YiF0PPR09po9h46JqpDI0+OPbjpvfFFZ6Xyufw0C6tu+XlnvbU6U9mb7el64xnL5p89NlIuxpsa53X0dg60tLV0NmRTTc1N6a50U31PU3NDXbY+2bD9F4cPRKKpCLQQShM7jjG1TDI6/PA3D2QWnW2fvXTB2pzPxrEjQtsCvk0IlQ+ELrkqgMw0WyrQA2OP/ehfL968WW/ZuPHUNWBwcFBu2rSJ33nrLdcsWNR30+N7j/DkTFWUKw6mimXEYhHUvBD1iQgb36WX9ux1g4np93oTw2O951/aEY+nGx794TPP9a1ecsnyMxe/syObyEzlnFpfW2Pn5ecsXPm6JV0Dr1vQumBJKppMN6Qb6xtTDQM9TQtyszUnX1KuUkIYsiVBEBS0Xw1VfeMi++ePP7lzYM2yq5oamxrLImp0jMglA3ZrkLMF2KUyuSrUXNfRQ5Av/OD6K/e9kin81iiwbt06BkB98zreWTTgqhuwTYAxjLgt4CoDKRjZbIqH9g+LZCKxJ9K2ZNy+tLPnqbs+vu+6r3//wjMvObdr5Mj04SXzu89dUZ9obF/WHU1ELTnfosT+8TyO+gbpqBVvMBptdWlJERvUppor8zuX7Gc7OWnsGBthayVFEBpSMVti77bRHbsOfeO8pva7k9kEDCwIKaDZAEqBNcNyyqBMJ6fOPu8j+Nd//OHgunWGTjEMkiAyQH22tbVpxd5j4+SUHFGfSUOzgVZzNnfiMkOFmRl09Z7xzMWvv+Lmo0eGyv7VV+/f+ejObauve917Vg50n5NyVdWLBLSgvS5tihXsGCtjHHHIKMFhQtE16NdlNDVnsDgdi8WXtvR3tqaant4eT+zaHnIkI0mHMM70qI4MvLvp5489vznb2lxccH5LXT60WBEIoYIfaigCLNcXqI5BtLSf23XF+gEi2oPfEhbFb876mBjA4ne89Uy27ZZDIxMcIUFaGyAMATZgY2CT4FK5TBzy7NN3ffrvbBIPnr3mzEsWvfbMW7rOWbp6dPfokd5Msn1RUyLbmohEZNnB8ekqTCqDi9uSeMf8LG7oz2B5JoVZk0QxX0NDXFoLO9PZC5e29Lz5ygVrX3/Niks8me5Q0Wx3srWrS9qJhsrWodFjx4a3IqiCDRmv4iJkhu9rSMcDMRG8mkEqG4vNX34lAJwIiyenAUuXbiIAWLC47xxPRuyK62ljjFShghQEHWqwCkDRtCmVHamVeb7vsvc7G9ae+bMP/ssjX1mxdtWXr337624p7B1/sd2SqikWicYlcS5XQTSTRlvMRnfcRtISIAJWtVnoq0ZwuAB4vqJ0PILA9VXcJ714Ucui3v9Z3zk+kh/e//zQtslDyRfGK0FhOld8ITc+cYXqb4Lrh4iXqvAMQNrA0wyjfEhbQzQ0Xwzgc0vmTPrkCDhh/4inUv1lX8GpuhBGQ4ch2LYgwDBKQ2qF0PMhiSeENeKd8ab39nztxk8+e87H/vLj73rPGz92yXl9azstwVECe4GmZCKGxngMMQgIBlxlYEuAQKhLERYigULoQTDQkI5Y8wxHlUeqkJD1XnsdFp3dSy3d6c55A10Nu3Y8Oz0zMQ7u6JduECJhNOwoI7Ql3KILFSEyYRXRhvp2APZGIcJTToXJspsCZaBcF7a0oUMFAoMJIBiw8mBcB7VidXT60Ud8YFHQ//YbFybTiaaJY7nja1pTPelkNBUCsNigPZVASAQJwBIAeG5JQdCGkYgLWDKGnAlhC4nOhphdyfviyWdyo4eO5Id1pTzkz+aOetVCbma8nK/MFmcbhGq0JDMkSBiNMGCwENBGkcmXoYOwIXnGsgbn2J4pzO2cT5oAHQT1nu9DhyEkz7kMZoAlQbAAQZBbmMH8xQvm/8XHt3+SjVqWzGS7o/FEc2823lwfs2NsDBMRZWM2QAKOMWiUc4VQ8bJ6oSSCDwNhE+yQAAKkBmIEbq+LJbbPmODIi7PT/uTEOCqTE5idLlbzhbHmwG0UnsshM4nQoFrxIaMEoxlSANpCY6p3UZNzbM8UNtxO2IiTIoABoObVYtVqDawNQRgQxFwEgABgQIaJFYMDdbwyU/nFkT37nt+7N4dEtnXxR991ydushuTZBEhiBgHwtEGdJWAJguH/92UCgGBAExAVBI8NpBCoS1jW0kXJhqau/tdOjLV2v7S7o6M8Pd0xvK99hxSesjkAVADt+QgrIRDOvSuSjoADAx3oSCSdjf9et8FSsRKEfggYzdASig0E2XPbJQMOQgjDmBmbOnzkwJBnx2LzL3rTuQs6u9tWzetrXChtaZEQxMZACkLRGFiGET1x8L+uGPPch2sYETFXLYcBBBGMa8zBPbXijmPlyaUD8WT/8raVtUKyZfE581aNvvRsj191QFqRrgUwtRCKGUJYIAbZgYHna+mb0D4lAm6fu0VxKTddqNZqIG1gjA8IC4YkjAaEADhCQKjR1tW+vKO7vlYpOhGn4uSOHprct7KloYNas/VGayPnHkfCEBQAI+eEPyE3iADfAJ5mJIVA7ddOiCEFgcBiZMgpP/fU0ee6u1ArTY0djpA/uWC5XCBtq1FXS6CqAkmAHQ0lGbKqGSBiw9qrlMJT04DbbwcAlKdyxWJuBqQ1jNaAiEKc4NJoAoXMwjDt/eWz27be87f3I7qyG/U9TRe9+9pLI6lIfeCHnh2RUQWCAZCQBFczFBMiBASGYRGgGZhUAZJSQoOhzIkTYCA0Bn7IKmYB6QRhaNfYUUmlyZmnnzuyZPklFSaGNVcoIj80EC6DoaAMICIRkETNGxqrnhIBG/ftIwCozOTH3UIeQhloP4SMEEgAxAylDHxpOCLjqKtL9Wd73mUHvYgpk4gsXDZv4cjxmWOLG1IrEjFbQBtowzAMeMYgCBmCCC4baAA1o2ARYEhAghEYhi0JhhkV3+iSE/qeF9R0ENRsW6mg6Fat3kwsk0nVl/NV1HJl2OUQvqcQIwaHhDAIQCkbkrgQDD8/MyfYRj6lgki1VDhamcwhGY1CuSEQGpDWENAgZoQ1QHAUIgi7h4eHVH5y0mub1yRnJvOlUJD2iOO+FwQAGz9U0MagysAxP8SumouiVqgajarRmAoJpdCAjIGBAUPACw1PVVQ4nfeq2vMqULWK8V0nDPxqvIHrlOGu4nQVXHSF9jQsSSAyYC+ArcHCB4KSkwdQ+G0dqt9MwImbUzg7+2J5asKLW0JyoBlKwWIDiwk2GCYwxMYGKzEf/W7CH5tyAKB7XmPvdLni7HlpapcTqNCw4RDgcrWGcd+HYzQapES9sEHM0MYgHypQqFBTGgyCNhrFQPHRqZozW6jllecUdeCVWLk1Z6Zc6uyu609lM7EwrHEkTiDSIFcBoYYkAyvwWSqFYGxsEoC+zZhfZR446TAIXTniFIuztXyxk9iAlYFkhiQxpwFBQIJisK3k6noz2rP4hmvDhtbmlUf2HXmqVA6jwdL+VR31yeZemWq2kpbt+opgAlTjMUz4ITKWgmNCTIYG7QqwbQk3EochoKY0H5v13QMjlZlSsTStfXda+05Bwq1ieKiy5KZLl4lYDGGuYGJaSlNTJ+4ogBAKIAWuuajNHN8GAPvWb6JTCYOMue5txSsWDrtVpzMiIkbVqlJk04inCaoCwFMU6tBEYvXJlu4zrkYq9pOxQwd37Ns9XOxdedbCYw3J+l1DDZ3RqJUAIZOoSwgeyiGUNr4/XYUVGrgMdEajaLcBnSWQBNxQw2OikaofjuWKk265OMFeaUa5xYJSfgFJJ5Gpi71mtugA5YCMormoBA1lFCwvABsjwqCiKkf2PzWn1JtOrSCydvNma3h4WKfqmprsaOQN0JJj8ToRiQpIiyDIgMIAlgBDg6qzufix2dH/M7Jj/2xDa7NtlDEhBAKSUtp21IpY8XjUjjSmErI0PoXJmSpeGmF0WxYujvjoS0kkG9PIlb1gwgl0ESymqq4zPJofKY5NH/ZKs6PGK8xUx2bHBi5oO2vh8vkfODRSYgShgK9hlIb2PJhaCO37xggppl86dHxi2yOfJqIA2HtqBAwPD4OIOHD9ysIl89/f1dkri1UDIYi0F8C2GQQNeSLYeuV8h5448oSzdO3h+MRBO9PZkg4U61K5VikHoXY0Uc0wxRMRu6ulLtKjNc5NK5zbINHRlEayIa0PzdRqu0ZLpf0Tlel8EJioLWn/zmPPTA6NHWYnP0G6XCjv2jl7yeUDH+N088DQkZyxtRHKD8FBCO2FgPEQ+qFhNxAjO57+clCYeBTr1kns22dOtSbIzCxu+5tbZ5etWLlGObMLJgsV09TeSX6tTLYAvKoDGRMQljCCjHTyxUzlTSvvy7xwJFYJlBdqR0tpmaofBkXPdXLVwDtWqnkFpYJ0U4brGlLaj9nB8VpY2nxoKrf92OzEeKFafHH/+P7ADUtRm7ivKxt96Js/+VG6gd3iVG28u58XDZy9+PY9L5VEWHUEhxpkMTgIoH0P7NeYQqLc/l86M/u2fghEBezdS7/JAZ5Ma2wu6besi5rbu5+AHadFF73NCsszsGMWpAgRKgXJFlTNNaXcCI8ePXBl+cNDjyU2nduSTnfEoslUQ6S+ucluqGuta2/rt+OpBhGPZWQkko7FYjFmErUgDKE51F7oQhtVyhVGI1IGPb3NvQsWdi4Ye2n4e9/54Ed+BLR61/23NfeqhoVvPHxwWNsSUmuCwFzuHJEKvqc0nKI8tO2hL/ql2Y/+rlbZ72qNzd1TjBnSkA3l6bHNMhZZVd++QAbVaZBFBB3A6BAq9DhiRaUK3FXlRz/4vbrsglrVq0lJpASzMWRCbUzgebVi6LsVt+oVy5Vq3qk4s2G1OhtUKtNetTzlzOZH2XNmR48cOVifjetSoTR2xuLeS2cy3f/ekxy6LtO98L8fHc6ZiKhJ5hCsAmilIEkjcMtsGY2JQ9umyxMj7wFzBevX47ed/sn3BgFo330OnWt+Wty3WSfq2i9NNs3T2psSkYgNFfgAgcgEJm5nWjjkgRxK9yf8LFwUYNsyYB0oFbg14sA3Xuiy8h1or6o8t6QdpxA4zowqFafDamHKK5Vy2qnl3ULhuA69SKKtbazO5K4xlfz7psN4yugyKeMTtAG0geEAyq/CpoiuTY7JsYPPfRLMj+P22+XcteoPbY7OwUV5VIPoZ4Wxgy3xdPuaTGun8qrTgojARkH7AZkw1DErvRjlwrz8TZkHUsd8qjkeMVQgA4ShpzytwpoOglpQq1a0W6sEfiUfVKsFVSvPBsVKwa/M5E1Yqk4P7y+1LltT2PvQfdGok/sbJ9LS5DlFACEZrcGsoZWC9l0wWFE1tIZ3/+yR0HNu/rX5vorzAfSybyOl/PLC86/6y5YF87VbGhM6UGSUgZcvwdKsOWQ5MTPyz7Oj0fdj7WqRnD2QTSaTCLUVSSajURWPRaSM2pJYaiZNQaCN4lCFOqTKrAkhw3zdp6eSQ++9cNnSlYPU0NtULE0ZKy6EChWMUXNbCTSYpaKaskZ3Pb2/VsxdAnDuxHb51WmP//91Y8H81EMzwweShumCdEsXsSW0X6oIsAFrJUhCx5LpsyhWWSNHD2ytDu8fsepTEVV1jcXGD40Kg7DmC7fqukHNVU7ghcWC8vyiV1h82bQ7JnSP87UP9nbN/7qO9daXy0VjxZRQHECFGmADozTDimiVL1ljO392wK3krwbRCHC7OBnh/wACtsxFCKLHypPHJ8oTE+dboj4ZzWQNa5ehDEFpwYCWsfQCJuutkWSmWjy8f1vwVx9w5C92RhANA+PKIPTCQIUFgwB+cffPc+G3npPN4z+9vNce/kp3W9/7HNMSLZeKLK2YMLHIXAOEAWMsTYiI8pGDYnLPL54Iffc6EA2BWZ6M6v/BU2In/iuIhGY2i4Rlfaa+bf719R09iEUtlkoZL3DJD5UhEbOC0IfynSe9ILi7NLL/SaxaZWN83EZzM2HXLgcdqxvPaNRvaYrLd1vEq6OJZhS9Ol12XBGJJklFGMZ2mLVnGJqCSlmUjg/XnNmpzwLrPgc8oAEWpyI8XqURVQkiDWYAuMaOJP46lqlbna1vRSxRB0iNUIesjVLEsMNSyQTKGfSUdXMtgSKGh4O6ef03XLCi97NRv9Y9Meug4Ouw6hOMYSEEwYDBwhCxFtpoOMUSnMLsw8aYvwbRzhPTpHSqwuNVnNEVJ4p85oQKngfgGisWP9OyIkulpFYCCxBBCIJWBj6b81V393bE4xw7OvTRKPTNYG4PtAERwbYsSMsCkQAD0FrD972x0PW3ahXcC6KHT+Sr8ldDlH/SQclX8Ckavy52MgC0AeiBjHSCTQuEFFB6F7rankcYChhDmE4oYDiOSOzDlqDXCSLJDAOgZLSa0tpMwPAOQG8DKHfCv/3ep/6nmBYXJ8h4JYIj/7G64li1yv4PmV5xQFr+/s77j68BrzQO//I8gk+cHP2GZ82J3+k/LX7Zb6dxGqdxGqdxGqdxGqfxh+L/Ao7Q7pJL8ggkAAAAAElFTkSuQmCC" alt="Aion" />
            <div class="brand-title">AION CLASSIC 5.0</div>
            <div class="brand-tag">MULTI-GAMESERVER</div>
        </div>
        <div class="header-actions">
            <button class="btn btn-success" onclick="controlServer('all', 'start')" title="Iniciar todos os servidores habilitados no config.json">
                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-play"/></svg>
                <span>Iniciar Todos</span>
            </button>
            <button class="btn btn-danger" onclick="controlServer('all', 'stop')" title="Parar todos os servidores em execução">
                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-stop"/></svg>
                <span>Parar Todos</span>
            </button>
            <button class="btn btn-compact" onclick="toggleCompactMode()" title="Alternar Modo Compacto (Mini Widget)">
                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-compact"/></svg>
                <span>Modo Compacto</span>
            </button>
        </div>
    </header>

    <!-- App Body -->
    <div class="app-body">
        <!-- Sidebar -->
        <aside>
            <nav class="nav-list">
                <a class="nav-item active" onclick="switchTab('dashboard', this)">
                    <svg class="svg-icon" viewBox="0 0 24 24"><use href="#icon-dash"/></svg>
                    <span>Visão Geral</span>
                </a>
                <a class="nav-item" onclick="switchTab('gs-servers', this)">
                    <svg class="svg-icon" viewBox="0 0 24 24"><use href="#icon-server"/></svg>
                    <span>Servidores GS</span>
                </a>
                <a class="nav-item" onclick="switchTab('properties', this)">
                    <svg class="svg-icon" viewBox="0 0 24 24"><use href="#icon-config"/></svg>
                    <span>Configurações</span>
                </a>
                <a class="nav-item" onclick="switchTab('database', this)">
                    <svg class="svg-icon" viewBox="0 0 24 24"><use href="#icon-db"/></svg>
                    <span>Banco de Dados</span>
                </a>
                <a class="nav-item" onclick="switchTab('logs', this)">
                    <svg class="svg-icon" viewBox="0 0 24 24"><use href="#icon-terminal"/></svg>
                    <span>Logs & Console</span>
                </a>
                <a class="nav-item" onclick="switchTab('network', this)">
                    <svg class="svg-icon" viewBox="0 0 24 24"><use href="#icon-network"/></svg>
                    <span>Arquitetura & Portas</span>
                </a>
            </nav>

            <div class="side-kpis">
                <div class="side-kpi-row">
                    <span>CPU Total:</span>
                    <b id="side-cpu">0.0%</b>
                </div>
                <div class="side-kpi-row">
                    <span>RAM Total:</span>
                    <b id="side-ram">0 MB</b>
                </div>
                <div class="side-kpi-row">
                    <span>Jogadores:</span>
                    <b id="side-players" style="color: #10b981;">0</b>
                </div>
                <div class="side-kpi-row">
                    <span>Tempo Ativo:</span>
                    <b id="side-uptime">00:00:00</b>
                </div>
            </div>
        </aside>

        <!-- Main Content -->
        <main>
            <!-- Tab 1: Visão Geral -->
            <div id="tab-dashboard" class="tab-content active">
                <div class="stage-header">
                    <div class="stage-title">Painel Geral de Operações</div>
                    <div class="stage-subtitle">Monitoramento em tempo real dos serviços ativos e GameServers independentes</div>
                </div>

                <div class="kpi-grid">
                    <div class="kpi-card">
                        <div class="kpi-label">Status do Cluster</div>
                        <div class="kpi-value" id="kpi-cluster-status">Verificando...</div>
                        <div class="kpi-sub" id="kpi-cluster-count">0 de 4 serviços online</div>
                    </div>
                    <div class="kpi-card">
                        <div class="kpi-label">Uso de CPU Host</div>
                        <div class="kpi-value" id="kpi-cpu-text">0.0%</div>
                        <div class="kpi-sub">Alocação dinâmica do cluster</div>
                    </div>
                    <div class="kpi-card">
                        <div class="kpi-label">Uso de Memória RAM</div>
                        <div class="kpi-value" id="kpi-ram-text">0 MB</div>
                        <div class="kpi-sub" id="kpi-host-ram">RAM Host: 0 / 0 MB</div>
                    </div>
                    <div class="kpi-card">
                        <div class="kpi-label">Jogadores Conectados</div>
                        <div class="kpi-value" id="kpi-players-count" style="color: #10b981;">0</div>
                        <div class="kpi-sub">Sincronização MySQL em tempo real</div>
                    </div>
                </div>

                <!-- Server Instances Cards -->
                <div class="section-label">
                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-server"/></svg>
                    <span>Instâncias de Servidores Habilitadas</span>
                </div>
                <div class="servers-grid" id="servers-container">
                    <!-- Populated dynamically -->
                </div>

                <!-- Live Central Terminal Console without extra banner -->
                <div class="dash-terminal-container">
                    <div class="term-header">
                        <div class="term-title">
                            <span class="status-dot online"></span>
                            <span>Console de Eventos ao Vivo</span>
                        </div>
                        <div class="term-filters" id="term-filters-pills">
                            <button class="term-pill active" onclick="setLogFilter('all', this)">Todos</button>
                            <button class="term-pill" onclick="setLogFilter('chat', this)">Chat</button>
                            <button class="term-pill" onclick="setLogFilter('login', this)">Login</button>
                            <button class="term-pill" onclick="setLogFilter('remake', this)">Remake</button>
                            <button class="term-pill" onclick="setLogFilter('gameforge', this)">GameForge</button>
                            <button class="term-pill" onclick="setLogFilter('battleroyale', this)">BattleRoyale</button>
                            <button class="term-pill" onclick="setLogFilter('launcher', this)">Launcher</button>
                        </div>
                        <div class="term-actions">
                            <button class="term-action-btn active" id="btn-autoscroll" onclick="toggleAutoScroll()" title="Rolar Automaticamente">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-chevron-down"/></svg>
                            </button>
                            <button class="term-action-btn" onclick="copyConsoleLogs()" title="Copiar Logs">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-copy"/></svg>
                            </button>
                            <button class="term-action-btn" onclick="clearLogsConsole()" title="Limpar Console">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-trash"/></svg>
                            </button>
                        </div>
                    </div>
                    <div class="term-body" id="dash-log-body"></div>
                </div>
            </div>

            <!-- Tab 2: Servidores GS (Fibonacci Telemetry & Operational Data) -->
            <div id="tab-gs-servers" class="tab-content">
                <div class="stage-header">
                    <div class="stage-title">Servidores GS & Telemetria Fibonacci</div>
                    <div class="stage-subtitle">Análise avançada por proporção áurea, latência de loop (tick) e telemetria operacional completa</div>
                </div>
                <div class="fib-container">
                    <!-- Fibonacci Chart Card -->
                    <div class="fib-chart-card">
                        <div class="fib-chart-header">
                            <div class="section-label">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-activity"/></svg>
                                <span>Retração de Fibonacci (Throughput & Latência de Loop)</span>
                            </div>
                            <div class="fib-levels">
                                <span><span class="fib-level-dot" style="background:#ef4444;"></span> 100.0% (Crítico 4GB)</span>
                                <span><span class="fib-level-dot" style="background:#f97316;"></span> 61.8% (Golden Ratio 16.18ms)</span>
                                <span><span class="fib-level-dot" style="background:#10b981;"></span> 38.2% (Baseline Estável)</span>
                                <span><span class="fib-level-dot" style="background:#38bdf8;"></span> 23.6% (Idle 1GB)</span>
                            </div>
                        </div>
                        <div class="fib-canvas-wrap">
                            <canvas id="fib-canvas" class="fib-canvas"></canvas>
                        </div>
                    </div>

                    <!-- Complete Operational Cards for the 3 GameServers -->
                    <div class="section-label">
                        <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-server"/></svg>
                        <span>Detalhamento Operacional dos GameServers Independentes</span>
                    </div>
                    <div class="gs-telemetry-grid" id="gs-telemetry-cards">
                        <!-- Populated dynamically with full operational data -->
                    </div>
                </div>
            </div>

            <!-- Tab 3: Configurações (.properties) -->
            <div id="tab-properties" class="tab-content">
                <div class="stage-header">
                    <div class="stage-title">Gerenciador de Configurações (.properties)</div>
                    <div class="stage-subtitle">Isolamento rigoroso por servidor com backup automático de segurança (.bak)</div>
                </div>
                <div class="prop-wrap">
                    <div class="prop-server-tabs" id="prop-srv-tabs">
                        <button class="prop-srv-btn active" onclick="selectPropServer('gameforge', this)">[GF] GameForge (GSID 1)</button>
                        <button class="prop-srv-btn" onclick="selectPropServer('remake', this)">[RM] Remake (GSID 2)</button>
                        <button class="prop-srv-btn" onclick="selectPropServer('battleroyale', this)">[BR] BattleRoyale (GSID 3)</button>
                        <button class="prop-srv-btn" onclick="selectPropServer('login', this)">[LS] Login Server</button>
                        <button class="prop-srv-btn" onclick="selectPropServer('chat', this)">[CS] Chat Server</button>
                    </div>
                    <div class="prop-main-stage">
                        <div class="prop-file-list">
                            <div class="prop-search-box">
                                <input type="text" class="prop-input" id="prop-file-search" placeholder="Buscar arquivo..." oninput="filterPropFiles()">
                            </div>
                            <div class="prop-files-scroll" id="prop-files-list">
                                <!-- Populated dynamically -->
                            </div>
                        </div>
                        <div class="prop-editor-pane">
                            <div class="prop-editor-top">
                                <div style="display:flex; align-items:center; gap:8px;">
                                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-config"/></svg>
                                    <span id="prop-current-filename" style="font-size:0.8rem; font-weight:700; color:#fff;">Selecione um arquivo</span>
                                </div>
                                <button class="btn btn-primary" onclick="saveCurrentProperties()">
                                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-save"/></svg>
                                    <span>Salvar Alterações (.bak)</span>
                                </button>
                            </div>
                            <div class="prop-editor-scroll" id="prop-editor-content">
                                <div style="color:var(--text-muted); font-size:0.8rem; text-align:center; padding-top:40px;">
                                    Selecione um arquivo de configuração na lista lateral para editar.
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Tab 4: Banco de Dados (Database Studio & MySQL Workbench) -->
            <div id="tab-database" class="tab-content">
                <div class="stage-header" style="flex-direction:row; justify-content:space-between; align-items:center;">
                    <div>
                        <div class="stage-title">Database Studio & Workbench</div>
                        <div class="stage-subtitle">Gerenciador completo de banco de dados: edição inline, inserção, exclusão e console SQL (MySQL + Fallback SQLite HA)</div>
                    </div>
                    <span id="db-engine-badge" class="brand-tag" style="font-size:0.75rem; padding:5px 12px;">Motor: Verificando...</span>
                </div>
                <div class="db-studio-wrap">
                    <div class="db-srv-tabs" id="db-srv-tabs">
                        <button class="prop-srv-btn active" onclick="selectDbStudio('cs', this)">[CS] aionclassic_cs</button>
                        <button class="prop-srv-btn" onclick="selectDbStudio('ls', this)">[LS] aionclassic_ls</button>
                        <button class="prop-srv-btn" onclick="selectDbStudio('remake', this)">[RM] aionclassic_gs2</button>
                        <button class="prop-srv-btn" onclick="selectDbStudio('gameforge', this)">[GF] aionclassic_gs</button>
                        <button class="prop-srv-btn" onclick="selectDbStudio('battleroyale', this)">[BR] aionclassic_gs3</button>
                    </div>
                    <div class="db-stage-grid">
                        <div class="db-schema-panel">
                            <div class="prop-search-box">
                                <input type="text" class="prop-input" id="db-table-search" placeholder="Filtrar tabelas..." oninput="filterDbTables()">
                            </div>
                            <div class="db-tables-list" id="db-tables-list">
                                <!-- Populated dynamically -->
                            </div>
                        </div>
                        <div class="db-data-panel">
                            <div class="db-data-top">
                                <div style="display:flex; align-items:center; gap:8px;">
                                    <span id="db-active-table-name" style="font-size:0.8rem; font-weight:700; font-family:var(--font-mono); color:#fff;">Tabela: --</span>
                                    <span id="db-total-records" style="font-size:0.7rem; color:var(--text-muted); font-family:var(--font-mono);"></span>
                                </div>
                                <div style="display:flex; gap:6px;">
                                    <button class="btn btn-success" style="padding:4px 10px; font-size:0.7rem;" onclick="openInsertRowModal()">
                                        <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-plus"/></svg> + Nova Linha
                                    </button>
                                    <button class="btn btn-danger" style="padding:4px 8px; font-size:0.7rem;" onclick="truncateActiveTable()">
                                        <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-trash"/></svg> Limpar Tabela
                                    </button>
                                    <button class="btn btn-secondary" style="padding:4px 8px; font-size:0.7rem;" onclick="exportTableData('csv')">
                                        <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-download"/></svg> CSV
                                    </button>
                                    <button class="btn btn-secondary" style="padding:4px 8px; font-size:0.7rem;" onclick="exportTableData('json')">
                                        <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-download"/></svg> JSON
                                    </button>
                                </div>
                            </div>
                            <div class="db-grid-scroll" id="db-grid-scroll">
                                <table class="db-table" id="db-data-table">
                                    <thead><tr id="db-table-head"><th>Nenhuma tabela selecionada</th></tr></thead>
                                    <tbody id="db-table-body"></tbody>
                                </table>
                            </div>
                            <div class="db-sql-console">
                                <div style="display:flex; justify-content:space-between; align-items:center; font-size:0.68rem; color:var(--text-muted);">
                                    <span>Console SQL (SELECT / UPDATE / INSERT / DELETE / DROP)</span>
                                    <div style="display:flex; gap:8px; align-items:center;">
                                        <span id="db-query-status">Pronto</span>
                                        <button class="btn btn-primary" style="padding:2px 8px; font-size:0.68rem;" onclick="executeCustomSql()">
                                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-play"/></svg> Executar
                                        </button>
                                    </div>
                                </div>
                                <textarea class="db-sql-textarea" id="db-sql-input" placeholder="Digite sua consulta SQL aqui (ex: SELECT * FROM players LIMIT 50;)..."></textarea>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Tab 5: Logs Geral -->
            <div id="tab-logs" class="tab-content">
                <div class="stage-header">
                    <div class="stage-title">Logs & Console Geral</div>
                    <div class="stage-subtitle">Visualização de alta densidade de mensagens de processo em tempo real</div>
                </div>
                <div class="dash-terminal-container" style="height:100%;">
                    <div class="term-header">
                        <div class="term-title">
                            <span class="status-dot online"></span>
                            <span>Registro Consolidado</span>
                        </div>
                        <div class="term-actions">
                            <button class="btn btn-secondary" style="padding:3px 8px; font-size:0.7rem;" onclick="copyConsoleLogs()">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-copy"/></svg> Copiar
                            </button>
                        </div>
                    </div>
                    <div class="term-body" id="fs-log-body"></div>
                </div>
            </div>

            <!-- Tab 6: Arquitetura & Portas (Visual config.json Editor) -->
            <div id="tab-network" class="tab-content">
                <div class="stage-header">
                    <div style="display:flex; justify-content:space-between; align-items:center;">
                        <div>
                            <div class="stage-title">Arquitetura, Portas & Editor Visual de Configurações</div>
                            <div class="stage-subtitle">Gerenciador completo do arquivo config.json com salvamento automático</div>
                        </div>
                        <button class="btn btn-primary" onclick="saveVisualConfig()">
                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-save"/></svg>
                            <span>Salvar no config.json</span>
                        </button>
                    </div>
                </div>
                <div class="cfg-editor-wrap">
                    <!-- Topologia e Portas Ativas -->
                    <div class="cfg-section-card">
                        <div class="cfg-card-title">
                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-network"/></svg>
                            <span>Mapeamento de Portas e Topologia do Ecossistema</span>
                        </div>
                        <table class="db-table">
                            <thead>
                                <tr>
                                    <th>Serviço</th>
                                    <th>GSID</th>
                                    <th>Porta Cliente</th>
                                    <th>Porta Interna</th>
                                    <th>Banco de Dados</th>
                                    <th>Heap JVM</th>
                                    <th>Status Config</th>
                                </tr>
                            </thead>
                            <tbody id="cfg-topology-tbody">
                                <!-- Populated dynamically from Config/config.json -->
                            </tbody>
                        </table>
                    </div>

                    <!-- Configurações Gerais do Launcher -->
                    <div class="cfg-section-card">
                        <div class="cfg-card-title">
                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-config"/></svg>
                            <span>Configurações Gerais do Launcher (launcher)</span>
                        </div>
                        <div class="cfg-form-grid">
                            <div class="cfg-field">
                                <label>Iniciar com o Windows</label>
                                <select id="cfg-start-windows">
                                    <option value="false">Não</option>
                                    <option value="true">Sim</option>
                                </select>
                            </div>
                            <div class="cfg-field">
                                <label>Auto-Iniciar Servidores ao Abrir</label>
                                <select id="cfg-auto-start">
                                    <option value="true">Sim (Orquestrado)</option>
                                    <option value="false">Não (Manual)</option>
                                </select>
                            </div>
                            <div class="cfg-field">
                                <label>Atraso de Sequência (segundos)</label>
                                <input type="number" id="cfg-seq-delay" min="1" max="60" value="5">
                            </div>
                            <div class="cfg-field">
                                <label>Limpeza de Logs Antigos (dias)</label>
                                <input type="number" id="cfg-clean-days" min="1" max="90" value="7">
                            </div>
                        </div>
                    </div>

                    <!-- Interface Gráfica e Portas Web -->
                    <div class="cfg-section-card">
                        <div class="cfg-card-title">
                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-dash"/></svg>
                            <span>Interface e Rede Web (gui)</span>
                        </div>
                        <div class="cfg-form-grid">
                            <div class="cfg-field">
                                <label>Porta HTTP do Painel</label>
                                <input type="number" id="cfg-http-port" value="18080">
                            </div>
                            <div class="cfg-field">
                                <label>Tema Visual</label>
                                <select id="cfg-theme">
                                    <option value="dark">Escuro (Dark Mode)</option>
                                </select>
                            </div>
                            <div class="cfg-field">
                                <label>Largura da Janela (px)</label>
                                <input type="number" id="cfg-win-width" value="1440">
                            </div>
                            <div class="cfg-field">
                                <label>Altura da Janela (px)</label>
                                <input type="number" id="cfg-win-height" value="900">
                            </div>
                        </div>
                    </div>

                    <!-- Configurações de Bancos MySQL -->
                    <div class="cfg-section-card">
                        <div class="cfg-card-title">
                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-db"/></svg>
                            <span>Bancos de Dados MySQL (databases)</span>
                        </div>
                        <div class="cfg-form-grid" id="cfg-dbs-grid">
                            <!-- Populated dynamically from config.databases -->
                        </div>
                    </div>

                    <!-- Configurações dos Servidores -->
                    <div class="cfg-section-card">
                        <div class="cfg-card-title">
                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-server"/></svg>
                            <span>Ativação & Gerenciamento de Servidores (servers)</span>
                        </div>
                        <div class="cfg-form-grid" id="cfg-servers-grid">
                            <!-- Populated dynamically from config.servers -->
                        </div>
                    </div>
                </div>
            </div>
        </main>
    </div>

    <!-- Compact Mini Widget -->
    <div id="compact-widget-container">
        <div class="cw-header" onmousedown="startCompactDrag(event)">
            <div class="cw-title">
                <img class="brand-logo" src="data:image/png;base64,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" style="width:20px;height:20px;border-radius:4px;" alt="Aion" />
                <span>AION CLASSIC 5.0</span>
                <span class="brand-tag" style="font-size:0.6rem; padding:1px 5px;">MINI HUD</span>
            </div>
            <div style="display:flex; align-items:center; gap:6px;">
                <button class="term-action-btn" onclick="toggleCompactMode()" title="Maximizar / Abrir Painel Principal">
                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-expand"/></svg>
                </button>
                <button class="term-action-btn" onclick="hideWindowToTray()" title="Fechar para a Bandeja">
                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-close"/></svg>
                </button>
            </div>
        </div>
        <div class="cw-grid" id="cw-grid-rows">
            <!-- Populated dynamically -->
        </div>
        <div class="cw-footer">
            <span>CPU: <b id="cw-cpu" style="color:#fff;">0.0%</b></span>
            <span>RAM: <b id="cw-ram" style="color:#fff;">0 MB</b></span>
            <span>Online: <b id="cw-online" style="color:#10b981;">0/4</b></span>
        </div>
    </div>

    <!-- Insert Row Modal -->
    <div class="modal-overlay" id="insert-row-modal">
        <div class="modal-card">
            <div class="modal-head">
                <span id="insert-modal-title">Inserir Nova Linha</span>
                <button class="term-action-btn" onclick="closeInsertRowModal()">
                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-close"/></svg>
                </button>
            </div>
            <div class="modal-body" id="insert-modal-fields">
                <!-- Dynamically filled with input for each column -->
            </div>
            <div class="modal-footer">
                <button class="btn btn-secondary" onclick="closeInsertRowModal()">Cancelar</button>
                <button class="btn btn-primary" onclick="submitInsertRow()">
                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-save"/></svg> Inserir Registro
                </button>
            </div>
        </div>
    </div>

    <!-- Toast Notification -->
    <div id="toast-msg">
        <svg class="svg-icon svg-icon-sm" style="color:var(--accent-cyan);" viewBox="0 0 24 24"><use href="#icon-check"/></svg>
        <span id="toast-text">Notificação</span>
    </div>

    <script>
        // Utilities
        function formatMemory(mb) {
            if (!mb || mb <= 0) return '0 MB';
            if (mb >= 1024) {
                return (mb / 1024.0).toFixed(1) + ' GB';
            }
            return mb.toFixed(0) + ' MB';
        }

        function formatUptime(secs) {
            if (!secs) return '00:00:00';
            const h = Math.floor(secs / 3600).toString().padStart(2, '0');
            const m = Math.floor((secs % 3600) / 60).toString().padStart(2, '0');
            const s = (secs % 60).toString().padStart(2, '0');
            return `${h}:${m}:${s}`;
        }

        function showToast(msg) {
            const t = document.getElementById('toast-msg');
            document.getElementById('toast-text').textContent = msg;
            t.style.display = 'flex';
            setTimeout(() => { t.style.display = 'none'; }, 3200);
        }

        // Window & Drag Controls
        function startCompactDrag(e) {
            if (e.target.closest('button')) return;
            fetch('/api/window/drag', { method: 'POST' }).catch(()=>{});
        }

        function hideWindowToTray() {
            fetch('/api/window/hide', { method: 'POST' }).catch(()=>{});
        }

        async function toggleCompactMode() {
            try {
                await fetch('/api/ui/compact', { method: 'POST' });
            } catch (e) {}
        }

        function setCompactMode(isCompact) {
            document.body.classList.toggle('compact-mode', isCompact);
        }

        // Tab Navigation
        let activeTabId = 'dashboard';
        function switchTab(tabId, el) {
            activeTabId = tabId;
            document.querySelectorAll('.tab-content').forEach(t => t.classList.remove('active'));
            document.querySelectorAll('.nav-item').forEach(n => n.classList.remove('active'));
            const target = document.getElementById('tab-' + tabId);
            if (target) target.classList.add('active');
            if (el) el.classList.add('active');

            if (tabId === 'gs-servers') {
                setTimeout(drawFibonacciChart, 30);
            } else if (tabId === 'properties') {
                loadPropertiesFiles();
            } else if (tabId === 'database') {
                loadDbSchema();
            } else if (tabId === 'logs') {
                syncFullLogsPane();
            } else if (tabId === 'network') {
                loadVisualConfig();
            }
        }

        // State & High-Performance Visibility-Aware Polling
        let currentState = null;
        let isAutoScroll = true;
        let activeLogFilter = 'all';
        let metricsInFlight = false;
        let logsInFlight = false;
        let lastServerSignature = '';
        let lastChartTimestamp = '';
        let lastLogId = 0;
        const MAX_UI_LOGS = 250;

        async function fetchMetrics() {
            if (document.hidden || metricsInFlight) return;
            metricsInFlight = true;
            try {
                const res = await fetch('/api/metrics');
                if (!res.ok) return;
                const data = await res.json();
                currentState = data;
                renderMetrics(data);
            } catch (e) {
            } finally {
                metricsInFlight = false;
            }
        }

        function getStatusMeta(status) {
            if (status === 'Online') return { cls: 'online', label: 'Online' };
            if (status === 'Starting') return { cls: 'starting', label: 'Iniciando' };
            if (status === 'Stopping') return { cls: 'starting', label: 'Parando' };
            if (status === 'Crashed') return { cls: 'crashed', label: 'Falhou' };
            return { cls: 'offline', label: 'Offline' };
        }

        function buildServerCardSkeletons(data) {
            const container = document.getElementById('servers-container');
            const cwGrid = document.getElementById('cw-grid-rows');
            const gsGrid = document.getElementById('gs-telemetry-cards');
            let cardsHtml = '';
            let cwRowsHtml = '';
            let gsTeleHtml = '';

            data.servers.forEach(s => {
                let borderClass = 'border-remake';
                if (s.name === 'chat') borderClass = 'border-chat';
                else if (s.name === 'login') borderClass = 'border-login';
                else if (s.name === 'gameforge') borderClass = 'border-gameforge';
                else if (s.name === 'battleroyale') borderClass = 'border-battleroyale';

                cardsHtml += `
                    <div class="server-card ${borderClass}" data-srv="${escapeHtml(s.name)}">
                        <div class="sc-head">
                            <div class="sc-title-group">
                                <div class="sc-title">
                                    <span class="sc-tag">${escapeHtml(s.tag)}</span>
                                    <span>${escapeHtml(s.label)}</span>
                                    ${s.gsid ? `<span class="sc-tag-gsid">GSID ${s.gsid}</span>` : ''}
                                </div>
                                <div class="sc-meta">DB: ${escapeHtml(s.db_name)} | Porta: ${s.port || '--'}</div>
                            </div>
                            <div class="status-pill offline" id="sc-pill-${s.name}">
                                <span class="status-dot"></span>
                                <span id="sc-status-${s.name}">Offline</span>
                            </div>
                        </div>

                        <div class="sc-metrics">
                            <div class="sc-metric-item">
                                <span class="sc-metric-label">Uso de CPU</span>
                                <span class="sc-metric-val" id="sc-cpu-${s.name}">0.0%</span>
                            </div>
                            <div class="sc-metric-item">
                                <span class="sc-metric-label">Memória</span>
                                <span class="sc-metric-val" id="sc-mem-${s.name}">0 MB</span>
                            </div>
                            <div class="sc-metric-item">
                                <span class="sc-metric-label">PID</span>
                                <span class="sc-metric-val" id="sc-pid-${s.name}">--</span>
                            </div>
                            <div class="sc-metric-item">
                                <span class="sc-metric-label">Tempo Ativo</span>
                                <span class="sc-metric-val" id="sc-up-${s.name}">00:00:00</span>
                            </div>
                        </div>

                        <div class="sc-actions">
                            <button class="sc-btn sc-btn-start" id="sc-btn-start-${s.name}" onclick="controlServer('${s.name}', 'start')">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-play"/></svg> Iniciar
                            </button>
                            <button class="sc-btn sc-btn-stop" id="sc-btn-stop-${s.name}" onclick="controlServer('${s.name}', 'stop')">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-stop"/></svg> Parar
                            </button>
                            <button class="sc-btn sc-btn-restart" id="sc-btn-restart-${s.name}" onclick="controlServer('${s.name}', 'restart')">
                                <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-refresh"/></svg> Reiniciar
                            </button>
                        </div>
                    </div>
                `;

                cwRowsHtml += `
                    <div class="cw-row">
                        <div class="cw-server-info">
                            <span class="status-dot offline" id="cw-dot-${s.name}"></span>
                            <span>[${escapeHtml(s.tag)}] ${escapeHtml(s.label)}</span>
                        </div>
                        <div class="cw-metrics">
                            <span id="cw-cpu-${s.name}">0.0%</span>
                            <span id="cw-mem-${s.name}">0 MB</span>
                        </div>
                    </div>
                `;

                if (s.is_gameserver) {
                    let cardClass = s.name === 'remake' ? 'card-rm' : (s.name === 'gameforge' ? 'card-gf' : 'card-br');
                    let gsidVal = s.gsid || '--';
                    let portVal = s.port || '--';
                    let dbVal = s.db_name || '--';
                    let heapVal = s.jvm_heap || 'Xms 1G / Xmx 4G';

                    gsTeleHtml += `
                        <div class="gs-tele-card ${cardClass}">
                            <div class="gs-tele-head">
                                <div class="gs-tele-title">
                                    <span class="sc-tag">${escapeHtml(s.tag)}</span>
                                    <span>${escapeHtml(s.label)}</span>
                                    <span class="sc-tag-gsid">GSID ${gsidVal}</span>
                                </div>
                                <div class="status-pill offline" id="gs-pill-${s.name}">
                                    <span class="status-dot"></span>
                                    <span id="gs-status-${s.name}">Offline</span>
                                </div>
                            </div>
                            <table class="gs-tele-table">
                                <tr><td class="label">Porta Cliente:</td><td class="val">${portVal}</td></tr>
                                <tr><td class="label">Porta LoginServer:</td><td class="val">9014</td></tr>
                                <tr><td class="label">Porta ChatServer:</td><td class="val">10241</td></tr>
                                <tr><td class="label">Banco MySQL:</td><td class="val" style="color:var(--accent-cyan);">${escapeHtml(dbVal)}</td></tr>
                                <tr><td class="label">Uso de CPU:</td><td class="val" id="gs-cpu-${s.name}">0.0%</td></tr>
                                <tr><td class="label">Memória RAM:</td><td class="val" id="gs-mem-${s.name}">0 MB</td></tr>
                                <tr><td class="label">Heap JVM:</td><td class="val">${escapeHtml(heapVal)}</td></tr>
                                <tr><td class="label">Tick Rate (Loop):</td><td class="val" style="color:#10b981;">16.18 ms (60 TPS)</td></tr>
                                <tr><td class="label">Jogadores Online:</td><td class="val" style="color:#10b981;" id="gs-players-${s.name}">0</td></tr>
                                <tr><td class="label">PID do Processo:</td><td class="val" id="gs-pid-${s.name}">--</td></tr>
                                <tr><td class="label">Tempo em Execução:</td><td class="val" id="gs-up-${s.name}">00:00:00</td></tr>
                            </table>
                            <div class="sc-actions" style="margin-top:6px;">
                                <button class="sc-btn sc-btn-start" id="gs-btn-start-${s.name}" onclick="controlServer('${s.name}', 'start')">
                                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-play"/></svg> Iniciar
                                </button>
                                <button class="sc-btn sc-btn-stop" id="gs-btn-stop-${s.name}" onclick="controlServer('${s.name}', 'stop')">
                                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-stop"/></svg> Parar
                                </button>
                                <button class="sc-btn sc-btn-restart" id="gs-btn-restart-${s.name}" onclick="controlServer('${s.name}', 'restart')">
                                    <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-refresh"/></svg> Reiniciar
                                </button>
                            </div>
                        </div>
                    `;
                }
            });

            if (container) container.innerHTML = cardsHtml;
            if (cwGrid) cwGrid.innerHTML = cwRowsHtml;
            if (gsGrid) gsGrid.innerHTML = gsTeleHtml || '<div style="color:var(--text-muted); font-size:0.8rem; padding:14px;">Nenhum GameServer habilitado no Config/config.json.</div>';
        }

        function renderMetrics(data) {
            // Sidebar KPIs
            document.getElementById('side-cpu').textContent = data.total_cpu.toFixed(1) + '%';
            document.getElementById('side-ram').textContent = formatMemory(data.total_memory_mb);
            document.getElementById('side-players').textContent = data.online_players_count;
            document.getElementById('side-uptime').textContent = formatUptime(data.uptime_secs);

            // Dashboard KPIs
            document.getElementById('kpi-cpu-text').textContent = data.total_cpu.toFixed(1) + '%';
            document.getElementById('kpi-ram-text').textContent = formatMemory(data.total_memory_mb);
            document.getElementById('kpi-host-ram').textContent = `RAM Host: ${formatMemory(data.os_used_memory_mb)} / ${formatMemory(data.os_total_memory_mb)}`;
            document.getElementById('kpi-players-count').textContent = data.online_players_count;

            const onlineCount = data.servers.filter(s => s.status === 'Online').length;
            const totalCount = data.servers.length;
            document.getElementById('kpi-cluster-count').textContent = `${onlineCount} de ${totalCount} serviços online`;
            document.getElementById('kpi-cluster-status').textContent = onlineCount === totalCount && totalCount > 0 ? 'Todos Operacionais' : (onlineCount > 0 ? 'Parcialmente Online' : 'Serviços Parados');

            // Rebuild DOM skeletons ONLY when enabled server list/metadata changes (eliminates 1Hz DOM teardown!)
            const signature = data.servers.map(s => `${s.name}:${s.gsid || ''}:${s.port || ''}:${s.db_name}:${s.jvm_heap || ''}`).join('|');
            if (signature !== lastServerSignature) {
                lastServerSignature = signature;
                buildServerCardSkeletons(data);
            }

            // In-place lightweight value updates
            data.servers.forEach(s => {
                const isOnline = s.status === 'Online';
                const isOffline = s.status === 'Offline';
                const isCrashed = s.status === 'Crashed';
                const meta = getStatusMeta(s.status);
                const cpuText = isOnline ? s.cpu_percent.toFixed(1) + '%' : '0.0%';
                const cpuColor = isOnline ? (s.cpu_percent > 60 ? '#f87171' : '#38bdf8') : '#64748b';
                const memText = formatMemory(s.memory_mb);
                const pidText = s.pid ? String(s.pid) : '--';
                const upText = formatUptime(s.uptime_secs);
                const startDisabled = (!isOffline && !isCrashed);
                const stopDisabled = !isOnline && s.status !== 'Starting';
                const restartDisabled = !isOnline;

                const pill = document.getElementById(`sc-pill-${s.name}`);
                if (pill) pill.className = `status-pill ${meta.cls}`;
                const stEl = document.getElementById(`sc-status-${s.name}`);
                if (stEl) stEl.textContent = meta.label;
                const cpuEl = document.getElementById(`sc-cpu-${s.name}`);
                if (cpuEl) { cpuEl.textContent = cpuText; cpuEl.style.color = cpuColor; }
                const memEl = document.getElementById(`sc-mem-${s.name}`);
                if (memEl) memEl.textContent = memText;
                const pidEl = document.getElementById(`sc-pid-${s.name}`);
                if (pidEl) pidEl.textContent = pidText;
                const upEl = document.getElementById(`sc-up-${s.name}`);
                if (upEl) upEl.textContent = upText;

                const bStart = document.getElementById(`sc-btn-start-${s.name}`);
                if (bStart) bStart.disabled = startDisabled;
                const bStop = document.getElementById(`sc-btn-stop-${s.name}`);
                if (bStop) bStop.disabled = stopDisabled;
                const bRest = document.getElementById(`sc-btn-restart-${s.name}`);
                if (bRest) bRest.disabled = restartDisabled;

                const cwDot = document.getElementById(`cw-dot-${s.name}`);
                if (cwDot) cwDot.className = `status-dot ${meta.cls}`;
                const cwCpu = document.getElementById(`cw-cpu-${s.name}`);
                if (cwCpu) cwCpu.textContent = cpuText;
                const cwMem = document.getElementById(`cw-mem-${s.name}`);
                if (cwMem) cwMem.textContent = memText;

                if (s.is_gameserver) {
                    const gPill = document.getElementById(`gs-pill-${s.name}`);
                    if (gPill) gPill.className = `status-pill ${meta.cls}`;
                    const gSt = document.getElementById(`gs-status-${s.name}`);
                    if (gSt) gSt.textContent = meta.label;
                    const gCpu = document.getElementById(`gs-cpu-${s.name}`);
                    if (gCpu) { gCpu.textContent = cpuText; gCpu.style.color = cpuColor; }
                    const gMem = document.getElementById(`gs-mem-${s.name}`);
                    if (gMem) gMem.textContent = memText;
                    const gPl = document.getElementById(`gs-players-${s.name}`);
                    if (gPl) gPl.textContent = isOnline ? String(data.online_players_count) : '0';
                    const gPid = document.getElementById(`gs-pid-${s.name}`);
                    if (gPid) gPid.textContent = pidText;
                    const gUp = document.getElementById(`gs-up-${s.name}`);
                    if (gUp) gUp.textContent = upText;

                    const gbStart = document.getElementById(`gs-btn-start-${s.name}`);
                    if (gbStart) gbStart.disabled = startDisabled;
                    const gbStop = document.getElementById(`gs-btn-stop-${s.name}`);
                    if (gbStop) gbStop.disabled = stopDisabled;
                    const gbRest = document.getElementById(`gs-btn-restart-${s.name}`);
                    if (gbRest) gbRest.disabled = restartDisabled;
                }
            });

            // Compact Mode footer
            document.getElementById('cw-cpu').textContent = data.total_cpu.toFixed(1) + '%';
            document.getElementById('cw-ram').textContent = formatMemory(data.total_memory_mb);
            document.getElementById('cw-online').textContent = `${onlineCount}/${totalCount}`;

            // Redraw Fibonacci canvas ONLY when its tab is active and new telemetry arrived
            if (activeTabId === 'gs-servers' && data.history && data.history.length > 1) {
                const latestTs = data.history[data.history.length - 1].timestamp;
                if (latestTs !== lastChartTimestamp) {
                    lastChartTimestamp = latestTs;
                    drawFibonacciChart();
                }
            }
        }

        // Server Controls
        async function controlServer(name, action) {
            try {
                showToast(`Executando ${action} em ${name}...`);
                const res = await fetch(`/api/control/${name}/${action}`, { method: 'POST' });
                const json = await res.json();
                if (json.status === 'ok') {
                    showToast(`Comando executado com sucesso!`);
                } else {
                    alert(`Falha: ${json.message || 'Erro desconhecido'}`);
                }
                fetchMetrics();
            } catch (e) {
                alert(`Erro de conexão: ${e.message}`);
            }
        }

        // Incremental Logs Console (zero DOM rebuild on idle ticks!)
        let logsCache = [];
        function createLogRowElement(e) {
            let tagClass = 'log-tag-launcher';
            if (e.server === 'chat') tagClass = 'log-tag-chat';
            else if (e.server === 'login') tagClass = 'log-tag-login';
            else if (e.server === 'remake') tagClass = 'log-tag-remake';
            else if (e.server === 'gameforge') tagClass = 'log-tag-gameforge';
            else if (e.server === 'battleroyale') tagClass = 'log-tag-battleroyale';

            let textClass = '';
            const lower = (e.message || '').toLowerCase();
            if (lower.includes('erro') || lower.includes('error') || lower.includes('fatal') || lower.includes('exception')) {
                textClass = 'error';
            } else if (lower.includes('aviso') || lower.includes('warn')) {
                textClass = 'warn';
            } else if (lower.includes('ok') || lower.includes('sucesso') || lower.includes('online')) {
                textClass = 'success';
            } else if (lower.includes('iniciando') || lower.includes('ready')) {
                textClass = 'info';
            }

            const row = document.createElement('div');
            row.className = 'log-entry';
            const timeSpan = document.createElement('span');
            timeSpan.className = 'log-time';
            timeSpan.textContent = e.timestamp;
            const tagSpan = document.createElement('span');
            tagSpan.className = `log-tag ${tagClass}`;
            tagSpan.textContent = `[${String(e.server || 'SYS').toUpperCase()}]`;
            const textSpan = document.createElement('span');
            textSpan.className = textClass ? `log-text ${textClass}` : 'log-text';
            textSpan.textContent = e.message;

            row.appendChild(timeSpan);
            row.appendChild(tagSpan);
            row.appendChild(textSpan);
            return row;
        }

        function appendLogsToContainer(el, entries) {
            if (!el || !entries.length) return;
            const frag = document.createDocumentFragment();
            entries.forEach(e => frag.appendChild(createLogRowElement(e)));
            el.appendChild(frag);
            while (el.childElementCount > MAX_UI_LOGS) {
                el.removeChild(el.firstElementChild);
            }
            if (isAutoScroll) {
                el.scrollTop = el.scrollHeight;
            }
        }

        function syncFullLogsPane() {
            const fsBody = document.getElementById('fs-log-body');
            if (!fsBody) return;
            fsBody.textContent = '';
            appendLogsToContainer(fsBody, logsCache);
        }

        async function fetchLogs(forceReset = false) {
            if (document.hidden || logsInFlight) return;
            if (forceReset) {
                lastLogId = 0;
                logsCache = [];
                const body = document.getElementById('dash-log-body');
                if (body) body.textContent = '';
                const fsBody = document.getElementById('fs-log-body');
                if (fsBody) fsBody.textContent = '';
            }
            logsInFlight = true;
            try {
                const qs = new URLSearchParams();
                if (activeLogFilter !== 'all') qs.set('server', activeLogFilter);
                if (lastLogId > 0) qs.set('since_id', String(lastLogId));
                const qStr = qs.toString();
                const res = await fetch(qStr ? `/api/logs?${qStr}` : '/api/logs');
                if (!res.ok) return;
                const entries = await res.json();
                if (!entries || entries.length === 0) return;

                lastLogId = entries[entries.length - 1].id || lastLogId;
                logsCache.push(...entries);
                if (logsCache.length > MAX_UI_LOGS) {
                    logsCache.splice(0, logsCache.length - MAX_UI_LOGS);
                }

                const body = document.getElementById('dash-log-body');
                appendLogsToContainer(body, entries);
                if (activeTabId === 'logs') {
                    const fsBody = document.getElementById('fs-log-body');
                    appendLogsToContainer(fsBody, entries);
                }
            } catch (e) {
            } finally {
                logsInFlight = false;
            }
        }

        function escapeHtml(str) {
            if (!str) return '';
            return String(str).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
        }

        function setLogFilter(filter, el) {
            activeLogFilter = filter;
            document.querySelectorAll('#term-filters-pills .term-pill').forEach(p => p.classList.remove('active'));
            if (el) el.classList.add('active');
            fetchLogs(true);
        }

        function toggleAutoScroll() {
            isAutoScroll = !isAutoScroll;
            const btn = document.getElementById('btn-autoscroll');
            if (btn) btn.classList.toggle('active', isAutoScroll);
        }

        function clearLogsConsole() {
            logsCache = [];
            const body = document.getElementById('dash-log-body');
            if (body) body.textContent = '';
            const fs = document.getElementById('fs-log-body');
            if (fs) fs.textContent = '';
        }

        function copyConsoleLogs() {
            const text = logsCache.map(e => `[${e.timestamp}] [${e.server}] ${e.message}`).join('\n');
            navigator.clipboard.writeText(text).then(() => showToast('Logs copiados para a área de transferência!'));
        }

        // Fibonacci Canvas Chart
        function drawFibonacciChart() {
            const canvas = document.getElementById('fib-canvas');
            if (!canvas) return;
            const ctx = canvas.getContext('2d');
            const dpr = window.devicePixelRatio || 1;
            const rect = canvas.getBoundingClientRect();
            canvas.width = rect.width * dpr;
            canvas.height = rect.height * dpr;
            ctx.scale(dpr, dpr);

            const w = rect.width;
            const h = rect.height;
            ctx.clearRect(0, 0, w, h);

            const levels = [
                { p: 1.0, color: 'rgba(239, 68, 68, 0.4)', label: '100.0% (Crítico 4.0GB Heap)' },
                { p: 0.786, color: 'rgba(244, 63, 94, 0.35)', label: '78.6% (GC Alert > 25ms)' },
                { p: 0.618, color: 'rgba(249, 115, 22, 0.45)', label: '61.8% (Golden Ratio 16.18ms / 2.47GB)' },
                { p: 0.50, color: 'rgba(234, 179, 8, 0.3)', label: '50.0% (Médio 2.0GB)' },
                { p: 0.382, color: 'rgba(16, 185, 129, 0.4)', label: '38.2% (Steady Baseline 1.53GB)' },
                { p: 0.236, color: 'rgba(56, 189, 248, 0.35)', label: '23.6% (Idle Xms 1.0GB)' },
                { p: 0.0, color: 'rgba(148, 163, 184, 0.2)', label: '0.0%' }
            ];

            levels.forEach(lvl => {
                const y = h - (lvl.p * (h - 24)) - 12;
                ctx.strokeStyle = lvl.color;
                ctx.setLineDash([4, 4]);
                ctx.beginPath();
                ctx.moveTo(35, y);
                ctx.lineTo(w - 10, y);
                ctx.stroke();

                ctx.fillStyle = lvl.color;
                ctx.font = '10px monospace';
                ctx.fillText(lvl.label, 2, y - 3);
            });
            ctx.setLineDash([]);

            // Plot real history curves
            if (currentState && currentState.history && currentState.history.length > 1) {
                const hist = currentState.history;
                const stepX = (w - 45) / Math.max(hist.length - 1, 1);

                // Total Memory curve
                ctx.strokeStyle = '#10b981';
                ctx.lineWidth = 2.2;
                ctx.beginPath();
                hist.forEach((pt, idx) => {
                    const x = 35 + idx * stepX;
                    const maxMem = 8192; // 8GB scale
                    const y = h - ((pt.total_mem_mb / maxMem) * (h - 24)) - 12;
                    if (idx === 0) ctx.moveTo(x, y);
                    else ctx.lineTo(x, y);
                });
                ctx.stroke();

                // Total CPU curve
                ctx.strokeStyle = '#38bdf8';
                ctx.lineWidth = 1.8;
                ctx.beginPath();
                hist.forEach((pt, idx) => {
                    const x = 35 + idx * stepX;
                    const y = h - ((pt.total_cpu / 100.0) * (h - 24)) - 12;
                    if (idx === 0) ctx.moveTo(x, y);
                    else ctx.lineTo(x, y);
                });
                ctx.stroke();
            }
        }

        // Properties Manager Segregation
        let allPropertiesFiles = [];
        let activePropServer = 'gameforge';
        let currentPropFile = null;

        async function loadPropertiesFiles() {
            try {
                const res = await fetch('/api/properties/list');
                const data = await res.json();
                allPropertiesFiles = data.files || [];
                renderPropFilesList();
            } catch (e) {}
        }

        function selectPropServer(srvId, el) {
            activePropServer = srvId;
            document.querySelectorAll('#prop-srv-tabs .prop-srv-btn').forEach(b => b.classList.remove('active'));
            if (el) el.classList.add('active');
            renderPropFilesList();
        }

        function renderPropFilesList() {
            const listEl = document.getElementById('prop-files-list');
            const search = (document.getElementById('prop-file-search').value || '').toLowerCase();
            if (!listEl) return;

            const filtered = allPropertiesFiles.filter(f => f.server_id === activePropServer && f.name.toLowerCase().includes(search));

            let html = '';
            filtered.forEach(f => {
                const isActive = currentPropFile && currentPropFile.full_path === f.full_path ? 'active' : '';
                html += `
                    <div class="prop-file-item ${isActive}" onclick="openPropertyFile('${encodeURIComponent(f.full_path)}')">
                        <div class="prop-file-name">${f.name}</div>
                        <div class="prop-file-cat">${f.category} (${(f.size_bytes / 1024).toFixed(1)} KB)</div>
                    </div>
                `;
            });

            listEl.innerHTML = html || '<div style="color:var(--text-muted); font-size:0.75rem; padding:10px;">Nenhum arquivo encontrado</div>';
        }

        function filterPropFiles() { renderPropFilesList(); }

        async function openPropertyFile(encodedPath) {
            const fullPath = decodeURIComponent(encodedPath);
            try {
                const res = await fetch(`/api/properties/file?path=${encodeURIComponent(fullPath)}&server=${activePropServer}`);
                const data = await res.json();
                if (data.status !== 'ok' || !data.file) {
                    alert('Erro ao carregar arquivo: ' + (data.message || 'Arquivo não encontrado'));
                    return;
                }
                const fileObj = data.file;
                currentPropFile = fileObj;
                const filename = (fileObj.rel_path || fileObj.full_path || '').split('\\').pop().split('/').pop();
                document.getElementById('prop-current-filename').textContent = filename;
                renderPropertiesEditor(fileObj.items || []);
                renderPropFilesList();
            } catch (e) {
                alert('Erro ao carregar arquivo: ' + e.message);
            }
        }

        function renderPropertiesEditor(items) {
            const pane = document.getElementById('prop-editor-content');
            if (!pane) return;

            const groups = {};
            items.forEach((item, idx) => {
                const cat = item.category || 'Geral';
                if (!groups[cat]) groups[cat] = [];
                groups[cat].push({ item, idx });
            });

            let html = '';
            for (const [catName, catItems] of Object.entries(groups)) {
                html += `
                    <div class="prop-category-block">
                        <div class="prop-category-title">
                            <svg class="svg-icon svg-icon-sm" viewBox="0 0 24 24"><use href="#icon-config"/></svg>
                            <span>${catName}</span>
                        </div>
                `;

                catItems.forEach(({ item, idx }) => {
                    html += `
                        <div class="prop-row">
                            <div class="prop-key" title="${escapeHtml(item.comment || '')}">${escapeHtml(item.key)}</div>
                            <input type="text" class="prop-val-input" id="prop-input-${idx}" data-key="${escapeHtml(item.key)}" value="${escapeHtml(item.value)}">
                        </div>
                    `;
                });

                html += `</div>`;
            }

            pane.innerHTML = html;
        }

        async function saveCurrentProperties() {
            if (!currentPropFile) return;

            const updates = {};
            currentPropFile.items.forEach((item, idx) => {
                const input = document.getElementById(`prop-input-${idx}`);
                if (input) updates[item.key] = input.value;
            });

            try {
                const res = await fetch('/api/properties/save', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        path: currentPropFile.full_path,
                        server: activePropServer,
                        updates
                    })
                });
                const json = await res.json();
                if (json.status === 'ok') {
                    showToast(`Salvo com sucesso! Backup: ${json.backup_path}`);
                } else {
                    alert('Erro ao salvar: ' + (json.message || 'Falha'));
                }
            } catch (e) {
                alert('Erro de rede: ' + e.message);
            }
        }

        // Database Studio & MySQL Workbench
        let activeStudioDb = 'cs';
        let currentDbTables = [];
        let activeTableName = null;
        let currentTableData = null;

        function selectDbStudio(dbId, el) {
            activeStudioDb = dbId;
            document.querySelectorAll('#db-srv-tabs .prop-srv-btn').forEach(b => b.classList.remove('active'));
            if (el) el.classList.add('active');
            loadDbSchema();
        }

        async function loadDbSchema() {
            try {
                const res = await fetch('/api/db/schema');
                const data = await res.json();
                if (data.status === 'ok') {
                    const dbObj = data.databases.find(d => d.id === activeStudioDb);
                    currentDbTables = dbObj ? dbObj.tables : [];
                    const badge = document.getElementById('db-engine-badge');
                    if (badge && dbObj) {
                        const isSqlite = (dbObj.name || '').startsWith('SQLite HA');
                        badge.textContent = isSqlite ? `Motor: SQLite (Fallback HA — ${dbObj.filename})` : `Motor: MySQL (${dbObj.name})`;
                        badge.style.background = isSqlite ? 'rgba(245, 158, 11, 0.16)' : 'rgba(56, 189, 248, 0.12)';
                        badge.style.color = isSqlite ? '#fbbf24' : '#38bdf8';
                        badge.style.borderColor = isSqlite ? 'rgba(245, 158, 11, 0.45)' : 'rgba(56, 189, 248, 0.25)';
                    }
                    renderDbTablesList();
                }
            } catch (e) {}
        }

        function renderDbTablesList() {
            const listEl = document.getElementById('db-tables-list');
            const search = (document.getElementById('db-table-search').value || '').toLowerCase();
            if (!listEl) return;

            const filtered = currentDbTables.filter(t => t.name.toLowerCase().includes(search));
            let html = '';
            filtered.forEach(t => {
                const isActive = activeTableName === t.name ? 'active' : '';
                const rowCnt = (t.row_count !== undefined && t.row_count !== null) ? t.row_count : (t.estimated_rows ?? 0);
                html += `
                    <div class="db-table-item ${isActive}" onclick="loadTableRows('${t.name}')">
                        <span>${escapeHtml(t.name)}</span>
                        <span class="db-table-cnt">${rowCnt}</span>
                    </div>
                `;
            });
            listEl.innerHTML = html || '<div style="color:var(--text-muted); font-size:0.75rem; padding:10px;">Nenhuma tabela</div>';
        }

        function filterDbTables() { renderDbTablesList(); }

        async function loadTableRows(tblName) {
            activeTableName = tblName;
            document.getElementById('db-active-table-name').textContent = `Tabela: ${tblName} (${activeStudioDb})`;
            renderDbTablesList();

            try {
                const res = await fetch(`/api/db/table/${tblName}/rows?db=${activeStudioDb}&page=1&limit=50`);
                const json = await res.json();
                if (json.status === 'ok') {
                    currentTableData = json.data;
                    document.getElementById('db-total-records').textContent = `(${json.data.total_rows} registros)`;
                    renderDataGrid(json.data);
                }
            } catch (e) {
                alert('Erro ao carregar dados: ' + e.message);
            }
        }

        function renderDataGrid(data) {
            const thead = document.getElementById('db-table-head');
            const tbody = document.getElementById('db-table-body');
            if (!thead || !tbody) return;

            let headHtml = '<th style="width:40px; text-align:center;">Ações</th>';
            data.columns.forEach(col => {
                headHtml += `<th>${col.name}</th>`;
            });
            thead.innerHTML = headHtml;

            let bodyHtml = '';
            data.rows.forEach((row, rowIdx) => {
                bodyHtml += '<tr>';
                // Actions column
                bodyHtml += `<td style="text-align:center;">
                    <button class="term-action-btn" onclick="deleteDbRow(${rowIdx})" title="Excluir Linha">
                        <svg class="svg-icon svg-icon-sm" style="color:#f87171;" viewBox="0 0 24 24"><use href="#icon-trash"/></svg>
                    </button>
                </td>`;

                data.columns.forEach(col => {
                    const val = row[col.name];
                    const displayVal = val !== null ? String(val) : 'NULL';
                    bodyHtml += `<td class="editable" data-col="${col.name}" data-row="${rowIdx}" ondblclick="editTableCell(this, ${rowIdx}, '${col.name}')" title="Clique duplo para editar: ${escapeHtml(displayVal)}">${escapeHtml(displayVal)}</td>`;
                });
                bodyHtml += '</tr>';
            });
            tbody.innerHTML = bodyHtml || '<tr><td colspan="10" style="text-align:center; padding:20px; color:var(--text-muted);">Tabela vazia</td></tr>';
        }

        // Inline Cell Editing
        function editTableCell(td, rowIdx, colName) {
            if (td.classList.contains('editing')) return;
            const originalVal = currentTableData.rows[rowIdx][colName];
            td.classList.add('editing');

            const input = document.createElement('input');
            input.type = 'text';
            input.className = 'db-cell-input';
            input.value = originalVal !== null ? originalVal : '';

            input.onblur = () => {
                const newVal = input.value;
                td.classList.remove('editing');
                td.textContent = newVal;
                if (newVal !== String(originalVal)) {
                    saveInlineCellUpdate(rowIdx, colName, newVal);
                }
            };

            input.onkeydown = (e) => {
                if (e.key === 'Enter') input.blur();
                if (e.key === 'Escape') {
                    td.classList.remove('editing');
                    td.textContent = originalVal !== null ? originalVal : 'NULL';
                }
            };

            td.innerHTML = '';
            td.appendChild(input);
            input.focus();
        }

        async function saveInlineCellUpdate(rowIdx, colName, newVal) {
            if (!activeTableName || !currentTableData) return;
            const row = currentTableData.rows[rowIdx];
            const pk = {};

            // Use primary key or fallback to all existing row values
            const pks = currentTableData.pk_columns || currentTableData.primary_keys || [];
            if (pks.length > 0) {
                pks.forEach(k => pk[k] = row[k]);
            } else {
                currentTableData.columns.forEach(c => pk[c.name] = row[c.name]);
            }

            const updates = {};
            updates[colName] = newVal;

            try {
                const res = await fetch(`/api/db/table/${activeTableName}/row`, {
                    method: 'PUT',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        db: activeStudioDb,
                        pk,
                        updates
                    })
                });
                const json = await res.json();
                if (json.status === 'ok') {
                    showToast('Linha atualizada com sucesso!');
                    currentTableData.rows[rowIdx][colName] = newVal;
                } else {
                    alert('Falha ao atualizar registro: ' + (json.message || 'Erro'));
                    loadTableRows(activeTableName);
                }
            } catch (e) {
                alert('Erro de conexão: ' + e.message);
            }
        }

        async function deleteDbRow(rowIdx) {
            if (!confirm('Deseja realmente excluir este registro?')) return;
            const row = currentTableData.rows[rowIdx];
            const pk = {};

            const pks = currentTableData.pk_columns || currentTableData.primary_keys || [];
            if (pks.length > 0) {
                pks.forEach(k => pk[k] = row[k]);
            } else {
                currentTableData.columns.forEach(c => pk[c.name] = row[c.name]);
            }

            try {
                const res = await fetch(`/api/db/table/${activeTableName}/row`, {
                    method: 'DELETE',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({
                        db: activeStudioDb,
                        pk
                    })
                });
                const json = await res.json();
                if (json.status === 'ok') {
                    showToast('Registro excluído com sucesso!');
                    loadTableRows(activeTableName);
                } else {
                    alert('Falha ao excluir registro: ' + (json.message || 'Erro'));
                }
            } catch (e) {
                alert('Erro de conexão: ' + e.message);
            }
        }

        // Insert Row Modal
        function openInsertRowModal() {
            if (!activeTableName || !currentTableData) {
                alert('Selecione uma tabela primeiro!');
                return;
            }
            document.getElementById('insert-modal-title').textContent = `Inserir Registro em ${activeTableName}`;
            const container = document.getElementById('insert-modal-fields');
            let html = '';

            currentTableData.columns.forEach(col => {
                html += `
                    <div class="cfg-field">
                        <label>${escapeHtml(col.name)} (${escapeHtml(col.type_name || col.col_type || 'VARCHAR')})</label>
                        <input type="text" id="insert-field-${col.name}" placeholder="NULL ou valor...">
                    </div>
                `;
            });

            container.innerHTML = html;
            document.getElementById('insert-row-modal').style.display = 'flex';
        }

        function closeInsertRowModal() {
            document.getElementById('insert-row-modal').style.display = 'none';
        }

        async function submitInsertRow() {
            if (!activeTableName || !currentTableData) return;
            const body = {};

            currentTableData.columns.forEach(col => {
                const input = document.getElementById(`insert-field-${col.name}`);
                if (input && input.value.trim() !== '') {
                    body[col.name] = input.value.trim();
                }
            });

            try {
                const res = await fetch(`/api/db/table/${activeTableName}/row?db=${activeStudioDb}`, {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(body)
                });
                const json = await res.json();
                if (json.status === 'ok') {
                    showToast('Novo registro inserido com sucesso!');
                    closeInsertRowModal();
                    loadTableRows(activeTableName);
                } else {
                    alert('Erro ao inserir: ' + (json.message || 'Falha'));
                }
            } catch (e) {
                alert('Erro de conexão: ' + e.message);
            }
        }

        async function truncateActiveTable() {
            if (!activeTableName) return;
            if (!confirm(`ATENÇÃO: Deseja realmente esvaziar todos os registros da tabela '${activeTableName}'?`)) return;

            try {
                const res = await fetch(`/api/db/table/${activeTableName}/truncate?db=${activeStudioDb}`, { method: 'POST' });
                const json = await res.json();
                if (json.status === 'ok') {
                    showToast(`Tabela '${activeTableName}' limpa com sucesso!`);
                    loadTableRows(activeTableName);
                } else {
                    alert('Erro ao limpar tabela: ' + (json.message || 'Falha'));
                }
            } catch (e) {
                alert('Erro de rede: ' + e.message);
            }
        }

        async function executeCustomSql() {
            const sql = document.getElementById('db-sql-input').value.trim();
            if (!sql) return;

            const statusEl = document.getElementById('db-query-status');
            statusEl.textContent = 'Executando...';

            try {
                const res = await fetch('/api/db/query', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ db: activeStudioDb, sql })
                });
                const json = await res.json();
                if (json.status === 'ok' && json.result) {
                    const r = json.result;
                    statusEl.textContent = `${r.execution_time_ms.toFixed(1)}ms | ${r.affected_rows} afetadas`;
                    if (r.is_select && r.columns && r.rows) {
                        const fakeData = {
                            columns: r.columns.map(name => ({ name })),
                            rows: r.rows.map(rowVals => {
                                const obj = {};
                                r.columns.forEach((c, idx) => obj[c] = rowVals[idx]);
                                return obj;
                            }),
                            total_rows: r.rows.length
                        };
                        renderDataGrid(fakeData);
                    } else {
                        showToast(`Sucesso! ${r.affected_rows} linhas afetadas.`);
                        loadDbSchema();
                    }
                } else {
                    statusEl.textContent = 'Erro!';
                    alert('Erro na consulta: ' + (json.message || 'Falha'));
                }
            } catch (e) {
                statusEl.textContent = 'Falha de rede';
            }
        }

        function exportTableData(type) {
            if (!currentTableData || !currentTableData.rows.length) {
                alert('Nenhum dado para exportar.');
                return;
            }

            let content = '';
            let mime = 'text/plain';
            let filename = `${activeTableName || 'table'}_${Date.now()}.${type}`;

            if (type === 'json') {
                content = JSON.stringify(currentTableData.rows, null, 2);
                mime = 'application/json';
            } else {
                const headers = currentTableData.columns.map(c => `"${c.name}"`).join(';');
                const rows = currentTableData.rows.map(r => {
                    return currentTableData.columns.map(c => `"${String(r[c.name] !== null ? r[c.name] : '').replace(/"/g, '""')}"`).join(';');
                }).join('\n');
                content = headers + '\n' + rows;
                mime = 'text/csv';
            }

            const blob = new Blob([content], { type: mime });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = filename;
            a.click();
            URL.revokeObjectURL(url);
            showToast(`Exportado como ${filename}`);
        }

        // Visual config.json Editor
        let runtimeConfig = null;

        async function loadVisualConfig() {
            try {
                const res = await fetch('/api/config');
                const data = await res.json();
                runtimeConfig = data;

                // Launcher settings
                document.getElementById('cfg-start-windows').value = String(data.launcher.start_with_windows);
                document.getElementById('cfg-auto-start').value = String(data.launcher.auto_start_servers_on_launch);
                document.getElementById('cfg-seq-delay').value = data.launcher.start_sequence_delay_seconds;
                document.getElementById('cfg-clean-days').value = data.launcher.clean_archived_logs_days;

                // GUI settings
                document.getElementById('cfg-http-port').value = data.gui.http_port;
                document.getElementById('cfg-theme').value = data.gui.theme;
                document.getElementById('cfg-win-width').value = data.gui.window_width;
                document.getElementById('cfg-win-height').value = data.gui.window_height;

                // Databases grid
                const dbGrid = document.getElementById('cfg-dbs-grid');
                let dbHtml = '';
                for (const [dbKey, dbCfg] of Object.entries(data.databases)) {
                    dbHtml += `
                        <div style="background:rgba(0,0,0,0.3); border:1px solid var(--border-subtle); border-radius:6px; padding:10px; display:flex; flex-direction:column; gap:6px;">
                            <div style="font-weight:700; color:var(--accent-cyan); font-size:0.78rem;">[${dbKey.toUpperCase()}] ${dbCfg.label || dbKey}</div>
                            <div class="cfg-field"><label>Host</label><input type="text" id="cfg-db-host-${dbKey}" value="${dbCfg.host}"></div>
                            <div class="cfg-field"><label>Porta</label><input type="number" id="cfg-db-port-${dbKey}" value="${dbCfg.port}"></div>
                            <div class="cfg-field"><label>Database</label><input type="text" id="cfg-db-name-${dbKey}" value="${dbCfg.database}"></div>
                            <div class="cfg-field"><label>Usuário</label><input type="text" id="cfg-db-user-${dbKey}" value="${dbCfg.user}"></div>
                            <div class="cfg-field"><label>Senha</label><input type="password" id="cfg-db-pass-${dbKey}" value="${dbCfg.password}"></div>
                        </div>
                    `;
                }
                dbGrid.innerHTML = dbHtml;

                // Servers grid & Dynamic Topology Table (100% driven by Config/config.json)
                const srvGrid = document.getElementById('cfg-servers-grid');
                const topoBody = document.getElementById('cfg-topology-tbody');
                let srvHtml = '';
                let topoHtml = '';

                const serverEntries = Object.entries(data.servers).sort(([kA, a], [kB, b]) => {
                    const rank = (k, s) => k === 'chat' ? 0 : (k === 'login' ? 1 : 2 + (s.gsid || 999));
                    return rank(kA, a) - rank(kB, b) || kA.localeCompare(kB);
                });

                for (const [srvKey, srvCfg] of serverEntries) {
                    const isGS = srvCfg.gsid !== null && srvCfg.gsid !== undefined || (srvKey !== 'chat' && srvKey !== 'login');
                    const dbKey = srvKey === 'chat' ? 'cs' : (srvKey === 'login' ? 'ls' : (data.databases[srvKey] ? srvKey : 'gs'));
                    const dbName = (data.databases[dbKey] && data.databases[dbKey].database) || '--';
                    const defaultPort = srvKey === 'chat' ? 10241 : (srvKey === 'login' ? 2106 : 7777);
                    const port = srvCfg.management_port || defaultPort;
                    const internalPort = srvKey === 'chat' ? '9021' : (srvKey === 'login' ? '9014' : '9014 (LS) / 10241 (CS)');
                    const xms = (srvCfg.jvm_args || []).find(a => a.startsWith('-Xms'))?.slice(4);
                    const xmx = (srvCfg.jvm_args || []).find(a => a.startsWith('-Xmx'))?.slice(4);
                    const heapLabel = xms && xmx ? `Xms ${xms} / Xmx ${xmx}` : (xmx || xms || 'Padrão JVM');

                    topoHtml += `
                        <tr>
                            <td style="color:${escapeHtml(srvCfg.color || '#38bdf8')}; font-weight:700;">[${escapeHtml(srvCfg.tag)}] ${escapeHtml(srvCfg.label)}</td>
                            <td>${isGS ? (srvCfg.gsid || '--') : '--'}</td>
                            <td>${port}</td>
                            <td>${internalPort}</td>
                            <td>${escapeHtml(dbName)}</td>
                            <td>${escapeHtml(heapLabel)}</td>
                            <td>
                                <span class="sc-tag-gsid" style="background:${srvCfg.enabled ? 'rgba(16,185,129,0.15)' : 'rgba(239,68,68,0.15)'}; color:${srvCfg.enabled ? '#10b981' : '#f87171'}; border-color:${srvCfg.enabled ? 'rgba(16,185,129,0.3)' : 'rgba(239,68,68,0.35)'};">
                                    ${srvCfg.enabled ? 'Habilitado' : 'Desabilitado'}
                                </span>
                            </td>
                        </tr>
                    `;

                    srvHtml += `
                        <div style="background:rgba(0,0,0,0.3); border:1px solid var(--border-subtle); border-radius:6px; padding:10px; display:flex; flex-direction:column; gap:6px;">
                            <div style="display:flex; justify-content:space-between; align-items:center;">
                                <span style="font-weight:700; color:#fff; font-size:0.8rem;">[${escapeHtml(srvCfg.tag)}] ${escapeHtml(srvCfg.label)}</span>
                                <select id="cfg-srv-enabled-${srvKey}" style="padding:2px 6px; font-size:0.7rem;">
                                    <option value="true" ${srvCfg.enabled ? 'selected' : ''}>Habilitado</option>
                                    <option value="false" ${!srvCfg.enabled ? 'selected' : ''}>Desabilitado</option>
                                </select>
                            </div>
                            ${isGS ? `<div class="cfg-field"><label>GSID</label><input type="number" id="cfg-srv-gsid-${srvKey}" value="${srvCfg.gsid || 1}"></div>` : ''}
                            <div class="cfg-field"><label>Porta de Gerenciamento / Cliente</label><input type="number" id="cfg-srv-port-${srvKey}" value="${port}"></div>
                            <div class="cfg-field"><label>Argumentos JVM</label><input type="text" id="cfg-srv-jvm-${srvKey}" value="${escapeHtml((srvCfg.jvm_args || []).join(' '))}"></div>
                        </div>
                    `;
                }
                if (topoBody) topoBody.innerHTML = topoHtml;
                srvGrid.innerHTML = srvHtml;
            } catch (e) {}
        }

        async function saveVisualConfig() {
            if (!runtimeConfig) return;

            // Launcher
            runtimeConfig.launcher.start_with_windows = document.getElementById('cfg-start-windows').value === 'true';
            runtimeConfig.launcher.auto_start_servers_on_launch = document.getElementById('cfg-auto-start').value === 'true';
            runtimeConfig.launcher.start_sequence_delay_seconds = parseInt(document.getElementById('cfg-seq-delay').value) || 5;
            runtimeConfig.launcher.clean_archived_logs_days = parseInt(document.getElementById('cfg-clean-days').value) || 7;

            // GUI
            runtimeConfig.gui.http_port = parseInt(document.getElementById('cfg-http-port').value) || 18080;
            runtimeConfig.gui.theme = document.getElementById('cfg-theme').value;
            runtimeConfig.gui.window_width = parseInt(document.getElementById('cfg-win-width').value) || 1440;
            runtimeConfig.gui.window_height = parseInt(document.getElementById('cfg-win-height').value) || 900;

            // Databases
            for (const dbKey of Object.keys(runtimeConfig.databases)) {
                const hostEl = document.getElementById(`cfg-db-host-${dbKey}`);
                const portEl = document.getElementById(`cfg-db-port-${dbKey}`);
                const nameEl = document.getElementById(`cfg-db-name-${dbKey}`);
                const userEl = document.getElementById(`cfg-db-user-${dbKey}`);
                const passEl = document.getElementById(`cfg-db-pass-${dbKey}`);

                if (hostEl) runtimeConfig.databases[dbKey].host = hostEl.value;
                if (portEl) runtimeConfig.databases[dbKey].port = parseInt(portEl.value) || 3306;
                if (nameEl) runtimeConfig.databases[dbKey].database = nameEl.value;
                if (userEl) runtimeConfig.databases[dbKey].user = userEl.value;
                if (passEl) runtimeConfig.databases[dbKey].password = passEl.value;
            }

            // Servers
            for (const srvKey of Object.keys(runtimeConfig.servers)) {
                const enEl = document.getElementById(`cfg-srv-enabled-${srvKey}`);
                const gsidEl = document.getElementById(`cfg-srv-gsid-${srvKey}`);
                const portEl = document.getElementById(`cfg-srv-port-${srvKey}`);
                const jvmEl = document.getElementById(`cfg-srv-jvm-${srvKey}`);

                if (enEl) runtimeConfig.servers[srvKey].enabled = enEl.value === 'true';
                if (gsidEl) runtimeConfig.servers[srvKey].gsid = parseInt(gsidEl.value) || 1;
                if (portEl) runtimeConfig.servers[srvKey].management_port = parseInt(portEl.value) || 7777;
                if (jvmEl) runtimeConfig.servers[srvKey].jvm_args = jvmEl.value.split(' ').filter(s => s.trim().length > 0);
            }

            try {
                const res = await fetch('/api/config', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify(runtimeConfig)
                });
                const json = await res.json();
                if (json.status === 'ok') {
                    showToast('Configurações salvas e aplicadas em tempo real!');
                    await loadVisualConfig();
                    await fetchMetrics();
                } else {
                    alert('Erro ao salvar configurações: ' + (json.message || 'Falha'));
                }
            } catch (e) {
                alert('Erro de rede: ' + e.message);
            }
        }

        // Initialization with visibility-aware polling (0% WebView2 CPU when hidden in tray!)
        window.addEventListener('DOMContentLoaded', () => {
            fetchMetrics();
            fetchLogs();
            setInterval(fetchMetrics, 1000);
            setInterval(() => fetchLogs(false), 1500);
            document.addEventListener('visibilitychange', () => {
                if (!document.hidden) {
                    fetchMetrics();
                    fetchLogs(false);
                }
            });
            window.addEventListener('resize', () => {
                if (activeTabId === 'gs-servers' && !document.hidden) {
                    drawFibonacciChart();
                }
            });
        });
    </script>
</body>
</html>
"##;
