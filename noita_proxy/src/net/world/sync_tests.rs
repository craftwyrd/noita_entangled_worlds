//! Runs several `WorldManager`s against each other over simulated reliable links,
//! with a plain material grid standing in for each player's game.
use super::world_model::encoding::{Header, PixelRun, RawPixel};
use super::*;
use std::collections::{BTreeMap, VecDeque};

const DIRT: u16 = 1;
const SAND: u16 = 2;
const AREA: usize = CHUNK_SIZE * CHUNK_SIZE;
const CRATER: std::ops::Range<usize> = 0..2000;
const C: ChunkCoord = ChunkCoord(0, 0);
type Grid = Vec<u16>;

fn save_at(name: &str) -> SaveState {
    let s = SaveState::new(format!(
        "{}/target/sync_tests/{name}",
        env!("CARGO_MANIFEST_DIR")
    ));
    s.mark_game_started();
    s
}

struct Player {
    w: WorldManager,
    game: BTreeMap<(i32, i32), Grid>,
}
impl Player {
    fn new(id: u64, save: SaveState) -> Self {
        let (w, ..) = WorldManager::new(id == 0, OmniPeerId(id), save);
        Player {
            w,
            game: BTreeMap::new(),
        }
    }
    fn cell(&mut self, c: ChunkCoord) -> &mut Grid {
        self.game
            .entry((c.0, c.1))
            .or_insert_with(|| vec![DIRT; AREA])
    }
    fn dig(&mut self, c: ChunkCoord) {
        self.cell(c)[CRATER].fill(0)
    }
    /// What world_sync.lua does: encode the chunk, then WORLD_END.
    fn scan(&mut self, c: ChunkCoord, pri: u8, pos: (i32, i32)) {
        let mut runs: Vec<PixelRun<RawPixel>> = Vec::new();
        for &m in self.cell(c).iter() {
            match runs.last_mut() {
                Some(r) if r.data.material == m => r.length += 1,
                _ => runs.push(PixelRun {
                    length: 1,
                    data: RawPixel {
                        material: m,
                        flags: 0,
                    },
                }),
            }
        }
        let k = CHUNK_SIZE as i32;
        let header = Header {
            x: c.0 * k,
            y: c.1 * k,
            w: 127,
            h: 127,
            run_count: runs.len() as u16,
        };
        self.w.add_update(NoitaWorldUpdate { header, runs });
        self.w.add_end(pri, &[pos.0, pos.1, pos.0, pos.1, 0, 0]);
    }
    fn craters(&mut self, c: ChunkCoord) -> usize {
        self.cell(c)[CRATER].iter().filter(|m| **m == 0).count()
    }
}

struct Net {
    p: Vec<Player>,
    links: BTreeMap<(usize, usize), VecDeque<WorldNetMessage>>,
}
impl Net {
    fn new(name: &str, n: u64) -> Self {
        let p = (0..n)
            .map(|i| Player::new(i, save_at(&format!("{name}{i}"))))
            .collect();
        Net {
            p,
            links: BTreeMap::new(),
        }
    }
    /// One proxy main-loop iteration for everybody, same order as net.rs.
    fn tick(&mut self) {
        let n = self.p.len();
        for i in 0..n {
            for from in 0..n {
                let q = std::mem::take(self.links.entry((from, i)).or_default());
                for m in q {
                    self.p[i].w.handle_msg(OmniPeerId(from as u64), m)
                }
            }
        }
        for i in 0..n {
            for m in self.p[i].w.get_emitted_msgs() {
                let to: Vec<usize> = match m.dst {
                    Destination::Peer(p) => vec![p.0 as usize],
                    Destination::Host => vec![0],
                    Destination::Broadcast => (0..n).filter(|t| *t != i).collect(),
                    _ => unreachable!(),
                };
                for t in to {
                    self.links
                        .entry((i, t))
                        .or_default()
                        .push_back(m.msg.clone())
                }
            }
            self.p[i].w.update();
            for u in self.p[i].w.get_noita_updates() {
                let u = NoitaWorldUpdate::load(&u);
                let k = CHUNK_SIZE as i32;
                let c = ChunkCoord(u.header.x.div_euclid(k), u.header.y.div_euclid(k));
                let g = self.p[i].cell(c);
                let mut o = 0;
                for r in &u.runs {
                    for _ in 0..r.length {
                        if r.data.material != u16::MAX {
                            g[o] = r.data.material
                        }
                        o += 1
                    }
                }
            }
        }
    }
    fn settle(&mut self) {
        for _ in 0..12 {
            self.tick()
        }
    }
}

/// Client owns C, host listens; both have seen the full chunk.
fn owned_by_client(name: &str, client_pri: u8, host_pri: u8) -> Net {
    let mut n = Net::new(name, 2);
    n.p[1].scan(C, client_pri, (1, 0));
    n.settle();
    n.p[0].scan(C, host_pri, (0, 0));
    n.settle();
    n
}

/// Control: handover while the client stays around.
#[test]
fn control_normal_handover() {
    let mut n = owned_by_client("a", 2, 0);
    n.p[0].dig(C);
    n.p[1].dig(C);
    n.p[1].scan(C, 2, (1, 0));
    n.settle();
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    for i in 0..40 {
        let v = if i % 2 == 0 { SAND } else { DIRT };
        n.p[1].cell(C)[9000] = v;
        n.p[1].scan(C, 2, (1, 0));
        n.settle();
        n.p[0].scan(C, 0, (0, 0));
        n.settle();
    }
    assert_eq!(n.p[0].craters(C), CRATER.len());
}

/// Control: owner leaves, nobody waiting for authority.
#[test]
fn control_leave_without_pending_handover() {
    let mut n = owned_by_client("b", 0, 0);
    n.p[0].dig(C);
    n.p[1].dig(C);
    n.p[1].scan(C, 0, (1, 0));
    n.settle();
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    n.p[1].scan(ChunkCoord(20, 0), 0, (20, 0));
    n.settle();
    n.p[0].cell(C)[9000] = SAND;
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    assert_eq!(n.p[0].craters(C), CRATER.len());
}

/// Owner leaves while the host is queued to take over.
#[test]
fn leave_with_pending_handover() {
    let mut n = owned_by_client("c", 2, 0);
    n.p[0].dig(C);
    n.p[1].dig(C);
    n.p[1].scan(C, 2, (1, 0));
    n.settle();
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    n.p[1].scan(ChunkCoord(20, 0), 0, (20, 0));
    n.settle();
    assert_eq!(n.p[0].craters(C), CRATER.len(), "terrain came back");
}

/// Owner disconnects.
#[test]
fn owner_disconnects() {
    let mut n = owned_by_client("d", 0, 0);
    n.p[0].dig(C);
    n.p[1].dig(C);
    n.p[1].scan(C, 0, (1, 0));
    n.settle();
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    n.p[0].w.handle_peer_left(OmniPeerId(1));
    n.p[1].w.reset();
    n.settle();
    n.p[0].cell(C)[9000] = SAND;
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    assert_eq!(n.p[0].craters(C), CRATER.len(), "terrain came back");
}

/// Host alone digs, quits, continues the run. The game kept the crater in its own save.
#[test]
fn save_and_continue() {
    let save = save_at("e0");
    let mut n = Net {
        p: vec![Player::new(0, save.clone())],
        links: BTreeMap::new(),
    };
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    n.p[0].dig(C);
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    let game = n.p[0].game.clone();
    drop(n);
    let mut n = Net {
        p: vec![Player::new(0, save)],
        links: BTreeMap::new(),
    };
    n.p[0].game = game;
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    assert_eq!(n.p[0].craters(C), CRATER.len(), "terrain came back");
}

/// Explosions queued for never-visited chunks must not leak into the next world.
#[test]
fn reset_clears_pending_explosions() {
    let mut n = Net::new("h", 1);
    n.p[0].w.explosion_pointer.insert(C, vec![0]);
    n.p[0].w.reset();
    assert!(n.p[0].w.explosion_pointer.is_empty());
}

/// The host is far away, so only another client has the latest terrain.
#[test]
fn owner_disconnects_while_another_client_listens() {
    let mut n = Net::new("salvage", 3);
    n.p[1].scan(C, 0, (1, 0));
    n.settle();
    n.p[2].scan(C, 0, (0, 0));
    n.settle();
    n.p[1].dig(C);
    n.p[1].scan(C, 0, (1, 0));
    n.settle();
    assert_eq!(n.p[2].craters(C), CRATER.len());
    n.p[2].w.handle_peer_left(OmniPeerId(1));
    n.p[0].w.handle_peer_left(OmniPeerId(1));
    n.p[1].w.reset();
    n.settle();
    n.p[2].scan(C, 0, (0, 0));
    n.settle();
    assert!(matches!(
        n.p[2].w.chunk_state.get(&C),
        Some(ChunkState::Authority { .. })
    ));
    assert_eq!(n.p[2].craters(C), CRATER.len(), "terrain came back");
}

/// The new authority must not get stuck if the old one disconnects mid-transfer.
#[test]
fn owner_disconnects_during_transfer() {
    let mut n = owned_by_client("transfer", 2, 0);
    n.p[0].w.handle_msg(
        OmniPeerId(0),
        WorldNetMessage::RequestAuthority {
            chunk: C,
            priority: 0,
            can_wait: false,
        },
    );
    assert_eq!(n.p[0].w.chunk_state.get(&C), Some(&ChunkState::Transfer));
    n.p[0].w.handle_peer_left(OmniPeerId(1));
    n.p[1].w.reset();
    n.settle();
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    assert!(matches!(
        n.p[0].w.chunk_state.get(&C),
        Some(ChunkState::Authority { .. })
    ));
}

/// The game closes and is started again while both proxies stay connected. The restarted game has
/// outdated terrain, `closed` lost its crater.
fn game_restarts(name: &str, closed: usize) {
    let mut n = owned_by_client(name, 0, 0);
    n.p[0].dig(C);
    n.p[1].dig(C);
    n.p[1].scan(C, 0, (1, 0));
    n.settle();
    let other = 1 - closed;
    n.p[closed].w.handle_own_game_closed();
    n.p[other].w.handle_peer_left(OmniPeerId(closed as u64));
    n.settle();
    n.p[closed].cell(C).fill(DIRT);
    n.p[closed].scan(C, 0, (closed as i32, 0));
    n.settle();
    n.p[other].cell(C)[9000] = SAND;
    n.p[other].scan(C, 0, (other as i32, 0));
    n.settle();
    for player in 0..2 {
        assert_eq!(
            n.p[player].craters(C),
            CRATER.len(),
            "terrain came back for {player}"
        );
    }
}

#[test]
fn authority_restarts_the_game() {
    game_restarts("restart_auth", 1);
}

#[test]
fn listening_host_restarts_the_game() {
    game_restarts("restart_host", 0);
}

/// The periodic save has to contain what an orderly exit would save, without changing anything.
#[test]
fn snapshot_includes_live_chunks() {
    let mut n = Net::new("snapshot", 1);
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    n.p[0].dig(C);
    n.p[0].scan(C, 0, (0, 0));
    n.settle();
    let mut chunk = Chunk::default();
    n.p[0].w.snapshot()[&C].apply_to_chunk(&mut chunk);
    assert!(CRATER.into_iter().all(|i| chunk.pixel(i).material == 0));
}

/// Chunks shared by the rays of an explosion must not change where the rays end.
#[test]
fn cached_rays_match_uncached_ones() {
    let mut w = Player::new(0, save_at("rays")).w;
    for (material, hp) in [(0, 100), (DIRT, 2000), (SAND, 700)] {
        w.materials.insert(material, (6, hp, CellType::Solid, 0));
    }
    for x in -12..12 {
        for y in -12..12 {
            // Some chunks are left out, some are only known to one of the models.
            let data = ChunkData::new(((x * 7 + y * 3) & 1) as u16 + 1);
            match (x * 5 + y * 11) & 7 {
                0 => continue,
                1 => w.outbound_model.apply_chunk_data(ChunkCoord(x, y), &data),
                2 => w.inbound_model.apply_chunk_data(ChunkCoord(x, y), &data),
                _ => {
                    w.chunk_storage.insert(ChunkCoord(x, y), data);
                }
            }
        }
    }
    let uncached = RayChunkCache {
        min: C,
        side: 0,
        chunks: Vec::new(),
    };
    for (x, y, r) in [(5, 200, 60), (-300, 40, 380), (64, 64, 1400)] {
        let cached = RayChunkCache::new(x, y, r);
        for i in 0..200 {
            let angle = TAU * i as f32 / 200.0;
            let end_x = x + (r as f32 * angle.cos()) as i32;
            let end_y = y + (r as f32 * angle.sin()) as i32;
            assert_eq!(
                w.do_ray(&cached, x, y, end_x, end_y, 1_000_000, 15, 1.0),
                w.do_ray(&uncached, x, y, end_x, end_y, 1_000_000, 15, 1.0),
            );
        }
    }
}
