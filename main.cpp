#include <bits/stdc++.h>
using namespace std;

using Clock = chrono::steady_clock;
using TP = Clock::time_point;

static const int MAXN = 90;
static const int ACTIONS = 5;
static const int MAXK = 10;

int N, E;
vector<int> adj[MAXN];
double imp[MAXN];

int u[2][MAXN], tl[2][MAXN];
bool canPlace[2][MAXN];
int Rrem;
double smoothV;
int rcV;

double KAP = 0.08;
double GAM = 0.40;
double S0 = 0.60;
double S1 = 0.08;
int RCAP = 3;

int SWEEPS = 3;
int KICKS = 14;
int DO_ITERS = 12;
int GAME_ITERS = 300;
int TURN_MS = 27;
int FIRST_MS = 600;

static uint64_t rngState = 88172645463325252ULL;
static inline uint32_t rnd() {
    rngState ^= rngState << 13;
    rngState ^= rngState >> 7;
    rngState ^= rngState << 17;
    return (uint32_t)(rngState >> 11);
}

struct Plan {
    int k = 0;
    int pick[5] = {0, 0, 0, 0, 0};
    int spread = -1;
};

static bool samePlan(const Plan& a, const Plan& b) {
    if (a.k != b.k || a.spread != b.spread) return false;
    int x[5], y[5];
    for (int i = 0; i < a.k; i++) { x[i] = a.pick[i]; y[i] = b.pick[i]; }
    sort(x, x + a.k);
    sort(y, y + a.k);
    for (int i = 0; i < a.k; i++)
        if (x[i] != y[i]) return false;
    return true;
}

struct Ev {
    int v[2][MAXN];
    int cnt[2][MAXN];
    signed char ctrl[MAXN];
    int nc0[MAXN], nc1[MAXN];
    double term[MAXN];
    double total;

    double calc(int i) const {
        int c0 = nc0[i], c1 = nc1[i];
        int a0 = v[0][i], a1 = v[1][i];
        if (c1 > c0 && a0 > 0) a0--;
        if (c0 > c1 && a1 > 0) a1--;
        int dr = c0 > c1 ? 1 : (c1 > c0 ? -1 : 0);
        int d = a0 - a1;
        int tp = tl[0][i] - (cnt[0][i] > 0);
        int tq = tl[1][i] - (cnt[1][i] > 0);
        double x = d + KAP * 5.0 * (min(tp, Rrem) - min(tq, Rrem)) + GAM * dr * rcV;
        return imp[i] * tanh(x / smoothV);
    }

    inline void setCtrl(int c) {
        int old = ctrl[c];
        int nw = v[0][c] > v[1][c] ? 1 : (v[1][c] > v[0][c] ? 2 : 0);
        if (old == nw) return;
        ctrl[c] = (signed char)nw;

        for (int nb : adj[c]) {
            if (old == 1) --nc0[nb];
            else if (old == 2) --nc1[nb];
            if (nw == 1) ++nc0[nb];
            else if (nw == 2) ++nc1[nb];
        }
    }

    inline void refresh(int i) {
        double t = calc(i);
        total += t - term[i];
        term[i] = t;
    }

    void init() {
        memcpy(v, u, sizeof(v));
        memset(cnt, 0, sizeof(cnt));
        memset(ctrl, 0, sizeof(ctrl));
        memset(nc0, 0, sizeof(nc0));
        memset(nc1, 0, sizeof(nc1));

        for (int i = 0; i < N; i++) setCtrl(i);

        total = 0;
        for (int i = 0; i < N; i++) {
            term[i] = calc(i);
            total += term[i];
        }
    }

    void place(int X, int c, int d) {
        v[X][c] += d;
        cnt[X][c] += d;
        setCtrl(c);
        refresh(c);
        for (int nb : adj[c]) refresh(nb);
    }

    void spread(int X, int s, int sg) {
        v[X][s] -= 5 * sg;
        for (int nb : adj[s]) v[X][nb] += sg;
        setCtrl(s);
        for (int nb : adj[s]) setCtrl(nb);
        refresh(s);
        for (int nb : adj[s]) {
            refresh(nb);
            for (int nn : adj[nb]) refresh(nn);
        }
    }

    void apply(int X, const Plan& p) {
        for (int j = 0; j < p.k; j++) {
            int c = p.pick[j];
            if (c >= 0 && c < N) place(X, c, +1);
        }
        if (p.spread >= 0 && p.spread < N) spread(X, p.spread, +1);
    }
};

static double payoff(const Plan& m, const Plan& o) {
    static Ev t;
    t.init();
    t.apply(0, m);
    t.apply(1, o);
    return t.total;
}

struct Multi {
    int side = 0, K = 0;
    double sign = 1;
    double w[MAXK];
    Ev ev[MAXK];
    Plan cur;

    void setup(int s, const vector<Plan>& oth, const vector<double>& ww) {
        side = s;
        sign = s == 0 ? 1.0 : -1.0;
        K = (int)oth.size();
        for (int k = 0; k < K; k++) {
            w[k] = ww[k];
            ev[k].init();
            ev[k].apply(1 - s, oth[k]);
        }
        cur = Plan();
    }

    inline double val() const {
        double s = 0;
        for (int k = 0; k < K; k++) s += w[k] * ev[k].total;
        return sign * s;
    }

    inline void unit(int c, int d) {
        for (int k = 0; k < K; k++) ev[k].place(side, c, d);
    }

    inline void spr(int s, int sg) {
        for (int k = 0; k < K; k++) ev[k].spread(side, s, sg);
    }

    void loadPlan(const Plan& np) {
        for (int j = 0; j < cur.k; j++) unit(cur.pick[j], -1);
        if (cur.spread >= 0) spr(cur.spread, -1);
        cur = np;
        for (int j = 0; j < cur.k; j++) unit(cur.pick[j], +1);
        if (cur.spread >= 0) spr(cur.spread, +1);
    }
};

static Multi G;

static void localSearch(Multi& M, const vector<int>& cand,
                        const vector<int>& spc, int sweeps, TP dl) {
    unsigned tick = 0;
    bool stop = false;
    auto up = [&]() { return ((++tick) & 7) == 0 && Clock::now() >= dl; };

    for (int sw = 0; sw < sweeps && !stop; sw++) {
        bool improved = false;

        for (int j = 0; j < M.cur.k && !stop; j++) {
            int old = M.cur.pick[j];
            double bv = M.val();
            M.unit(old, -1);
            int bc = old;
            for (int c : cand) {
                if (c == old) continue;
                M.unit(c, +1);
                double vv = M.val();
                M.unit(c, -1);
                if (vv > bv + 1e-9) { bv = vv; bc = c; }
                if (up()) { stop = true; break; }
            }
            M.unit(bc, +1);
            M.cur.pick[j] = bc;
            if (bc != old) improved = true;
        }

        if (!stop && !spc.empty()) {
            int old = M.cur.spread;
            double bv = M.val();
            int bs = old;
            if (old >= 0) {
                M.spr(old, -1);
                double vn = M.val();
                if (vn > bv + 1e-9) { bv = vn; bs = -1; }
            }
            for (int s : spc) {
                if (s == old) continue;
                M.spr(s, +1);
                double vv = M.val();
                M.spr(s, -1);
                if (vv > bv + 1e-9) { bv = vv; bs = s; }
                if (up()) { stop = true; break; }
            }
            if (bs >= 0) M.spr(bs, +1);
            M.cur.spread = bs;
            if (bs != old) improved = true;
        }

        if (!improved) break;
    }
}

static Plan optimizeSide(int side, const vector<Plan>& oth,
                         const vector<double>& wt, const Plan* init,
                         int sweeps, int kicks, TP deadline) {
    vector<int> cand, spc;
    for (int i = 0; i < N; i++) {
        if (canPlace[side][i]) cand.push_back(i);
        if (u[side][i] >= 5) spc.push_back(i);
    }
    if (cand.empty()) return init ? *init : Plan();

    Multi& M = G;
    M.setup(side, oth, wt);

    unsigned tick = 0;
    bool stop = false;
    auto up = [&]() { return ((++tick) & 7) == 0 && Clock::now() >= deadline; };

    if (init) {
        M.loadPlan(*init);
    } else {
        for (int step = 0; step < ACTIONS; step++) {
            int bc = cand[0];
            double bv = -1e18;
            if (!stop) {
                for (int c : cand) {
                    M.unit(c, +1);
                    double vv = M.val();
                    M.unit(c, -1);
                    if (vv > bv) { bv = vv; bc = c; }
                    if (up()) { stop = true; break; }
                }
            }
            M.unit(bc, +1);
            M.cur.pick[M.cur.k++] = bc;
        }
    }

    localSearch(M, cand, spc, sweeps, deadline);

    if (kicks > 0 && M.cur.k > 0) {
        Plan best = M.cur;
        double bestV = M.val();
        for (int it = 0; it < kicks; it++) {
            if (Clock::now() >= deadline) break;
            int nchg = 1 + (rnd() % 3 == 0);
            for (int q = 0; q < nchg; q++) {
                int j = rnd() % M.cur.k;
                int c = cand[rnd() % cand.size()];
                M.unit(M.cur.pick[j], -1);
                M.unit(c, +1);
                M.cur.pick[j] = c;
            }
            localSearch(M, cand, spc, 2, deadline);
            double vv = M.val();
            if (vv > bestV + 1e-9) { best = M.cur; bestV = vv; }
            else M.loadPlan(best);
        }
        return best;
    }
    return M.cur;
}

static double solveGame(const vector<vector<double>>& A, int m, int n,
                        vector<double>& x, vector<double>& y) {
    x.assign(m, 1.0 / m);
    y.assign(n, 1.0 / n);
    if (m == 1 && n == 1) return A[0][0];

    vector<double> rx(m, 0.0), ry(n, 0.0), sx(m), sy(n), ax(m, 0.0), ay(n, 0.0);
    vector<double> ux(m), uy(n);
    double wsum = 0;

    for (int t = 1; t <= GAME_ITERS; t++) {
        double s = 0;
        for (int i = 0; i < m; i++) s += rx[i];
        for (int i = 0; i < m; i++) sx[i] = s > 1e-12 ? rx[i] / s : 1.0 / m;
        s = 0;
        for (int j = 0; j < n; j++) s += ry[j];
        for (int j = 0; j < n; j++) sy[j] = s > 1e-12 ? ry[j] / s : 1.0 / n;

        for (int i = 0; i < m; i++) {
            double a = 0;
            for (int j = 0; j < n; j++) a += A[i][j] * sy[j];
            ux[i] = a;
        }
        for (int j = 0; j < n; j++) {
            double a = 0;
            for (int i = 0; i < m; i++) a -= A[i][j] * sx[i];
            uy[j] = a;
        }

        double vx = 0, vy = 0;
        for (int i = 0; i < m; i++) vx += sx[i] * ux[i];
        for (int j = 0; j < n; j++) vy += sy[j] * uy[j];
        for (int i = 0; i < m; i++) rx[i] = max(0.0, rx[i] + ux[i] - vx);
        for (int j = 0; j < n; j++) ry[j] = max(0.0, ry[j] + uy[j] - vy);

        for (int i = 0; i < m; i++) ax[i] += t * sx[i];
        for (int j = 0; j < n; j++) ay[j] += t * sy[j];
        wsum += t;
    }

    double val = 0;
    for (int i = 0; i < m; i++) x[i] = ax[i] / wsum;
    for (int j = 0; j < n; j++) y[j] = ay[j] / wsum;
    for (int i = 0; i < m; i++)
        for (int j = 0; j < n; j++) val += x[i] * A[i][j] * y[j];
    return val;
}

static void supportOf(const vector<double>& p, const vector<Plan>& S,
                      vector<Plan>& out, vector<double>& wt) {
    out.clear();
    wt.clear();
    double s = 0;
    int arg = 0;
    for (int i = 0; i < (int)p.size(); i++) {
        if (p[i] > p[arg]) arg = i;
        if (p[i] >= 0.03) {
            out.push_back(S[i]);
            wt.push_back(p[i]);
            s += p[i];
        }
    }
    if (out.empty()) {
        out.push_back(S[arg]);
        wt.push_back(1.0);
        s = 1.0;
    }
    for (double& w : wt) w /= s;
}

static bool inList(const vector<Plan>& L, const Plan& p) {
    for (const Plan& q : L)
        if (samePlan(q, p)) return true;
    return false;
}

static Plan decide(TP deadline) {
    Plan noop;
    vector<Plan> Ms, Os;
    vector<vector<double>> A;

    Plan o0 = optimizeSide(1, vector<Plan>{noop}, vector<double>{1.0},
                           nullptr, SWEEPS, 0, deadline);
    Plan m0 = optimizeSide(0, vector<Plan>{o0}, vector<double>{1.0},
                           nullptr, SWEEPS, KICKS, deadline);
    Ms.push_back(m0);
    Os.push_back(o0);
    A.push_back(vector<double>{payoff(m0, o0)});

    vector<double> x, y;
    const double EPS = 1e-6;
    double lastDur = 0;

    vector<Plan> oo, mm;
    vector<double> wo, wm;

    for (int iter = 0; iter < DO_ITERS; iter++) {
        auto t0 = Clock::now();
        if (t0 + chrono::duration_cast<Clock::duration>(
                     chrono::duration<double>(lastDur * 1.3)) >= deadline)
            break;

        double v = solveGame(A, (int)Ms.size(), (int)Os.size(), x, y);

        supportOf(y, Os, oo, wo);
        supportOf(x, Ms, mm, wm);

        int bx = 0;
        for (int i = 0; i < (int)x.size(); i++)
            if (x[i] > x[bx]) bx = i;
        int by = 0;
        for (int j = 0; j < (int)y.size(); j++)
            if (y[j] > y[by]) by = j;

        Plan mn = optimizeSide(0, oo, wo, (iter & 1) ? &Ms[bx] : nullptr,
                               SWEEPS, KICKS, deadline);
        Plan on = optimizeSide(1, mm, wm, (iter & 1) ? &Os[by] : nullptr,
                               SWEEPS, KICKS, deadline);

        double vm = 0;
        for (int j = 0; j < (int)Os.size(); j++) vm += y[j] * payoff(mn, Os[j]);
        double vo = 0;
        for (int i = 0; i < (int)Ms.size(); i++) vo += x[i] * payoff(Ms[i], on);

        bool addM = vm > v + EPS && !inList(Ms, mn) && (int)Ms.size() < MAXK;
        bool addO = vo < v - EPS && !inList(Os, on) && (int)Os.size() < MAXK;

        if (addM) {
            Ms.push_back(mn);
            A.push_back(vector<double>(Os.size()));
            for (int j = 0; j < (int)Os.size(); j++)
                A.back()[j] = payoff(mn, Os[j]);
        }
        if (addO) {
            Os.push_back(on);
            int nj = (int)Os.size() - 1;
            for (int i = 0; i < (int)Ms.size(); i++) {
                if ((int)A[i].size() < (int)Os.size()) A[i].resize(Os.size());
                A[i][nj] = payoff(Ms[i], on);
            }
        }

        lastDur = chrono::duration<double>(Clock::now() - t0).count();
        if (!addM && !addO) break;
    }

    if (Ms.size() == 1) return Ms[0];

    solveGame(A, (int)Ms.size(), (int)Os.size(), x, y);

    int best = 0;
    double bs = -1e18;
    for (int i = 0; i < (int)Ms.size(); i++) {
        double s = 0;
        for (int j = 0; j < (int)Os.size(); j++) s += y[j] * A[i][j];
        s += 1e-4 * x[i];
        if (s > bs) { bs = s; best = i; }
    }
    return Ms[best];
}

static void updateOpponentReach() {
    for (int i = 0; i < N; i++) {
        bool reachable = false;
        if (tl[1][i] > 0) {
            if (u[1][i] > 0) {
                reachable = true;
            } else {
                for (int nb : adj[i]) {
                    if (u[1][nb] > u[0][nb]) {
                        reachable = true;
                        break;
                    }
                }
            }
        }
        canPlace[1][i] = reachable;
    }
}

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    cin >> N >> E;
    if (N <= 0 || N > MAXN) return 0;

    for (int i = 0; i < E; i++) {
        int a, b;
        cin >> a >> b;
        if (a >= 0 && a < N && b >= 0 && b < N) {
            adj[a].push_back(b);
            adj[b].push_back(a);
        }
    }

    for (int i = 0; i < N; i++)
        imp[i] = 1.0 + 0.12 * log1p((double)adj[i].size());

    int turn = 0;

    while (true) {
        for (int i = 0; i < N; i++) {
            int mine, tm, oth, to, can;
            if (!(cin >> mine >> tm >> oth >> to >> can)) return 0;
            u[0][i] = mine;
            tl[0][i] = tm;
            u[1][i] = oth;
            tl[1][i] = to;
            canPlace[0][i] = can;
        }

        auto start = Clock::now();
        auto deadline = start + chrono::milliseconds(turn == 0 ? FIRST_MS : TURN_MS);

        Rrem = max(0, N - 1 - turn);
        smoothV = max(0.1, S0 + S1 * Rrem);
        rcV = min(max(0, Rrem), RCAP);

        updateOpponentReach();

        Plan best = decide(deadline);

        int out[ACTIONS];
        int k = 0;
        for (int j = 0; j < best.k && k < ACTIONS; j++) out[k++] = best.pick[j];

        int fill = k > 0 ? out[0] : 0;
        if (k == 0) {
            for (int i = 0; i < N; i++) {
                if (canPlace[0][i]) { fill = i; break; }
            }
        }
        while (k < ACTIONS) out[k++] = fill;

        for (int i = 0; i < ACTIONS; i++) cout << out[i] << '\n';

        if (best.spread >= 0 && best.spread < N && u[0][best.spread] >= 5)
            cout << best.spread << '\n';
        else
            cout << "NONE\n";

        cout.flush();
        turn++;
    }
    return 0;
}
