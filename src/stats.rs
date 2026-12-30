#[derive(Debug)]
pub struct RunStats {
    pub build_ms: f64,
    pub force_ms: f64,
    pub integrate_ms: f64,
    pub peak_node_count: usize,
    pub node_capacity: usize,
    pub particle_count: usize,
    pub particle_bytes: usize,
    pub node_pool_bytes: usize,
    pub traversal_stack_bytes: usize,
    pub tree_build_transient_bytes: usize,
}

impl RunStats {
    pub const fn zero() -> Self {
        Self {
            build_ms: 0.0,
            force_ms: 0.0,
            integrate_ms: 0.0,
            peak_node_count: 0,
            node_capacity: 0,
            particle_count: 0,
            particle_bytes: 0,
            node_pool_bytes: 0,
            traversal_stack_bytes: 0,
            tree_build_transient_bytes: 0,
        }
    }

    pub fn node_utilization(&self) -> f64 {
        if self.node_capacity == 0 {
            return 0.0;
        }
        self.peak_node_count as f64 / self.node_capacity as f64
    }

    pub fn workspace_bytes(&self) -> usize {
        self.particle_bytes
            + self.node_pool_bytes
            + self.traversal_stack_bytes
            + self.tree_build_transient_bytes
    }

    pub fn bytes_per_particle(&self) -> f64 {
        if self.particle_count == 0 {
            return 0.0;
        }
        self.workspace_bytes() as f64 / self.particle_count as f64
    }

    pub fn total_ms(&self) -> f64 {
        self.build_ms + self.force_ms + self.integrate_ms
    }

    pub fn avg_step_ms(&self, steps: usize) -> f64 {
        if steps == 0 {
            return 0.0;
        }
        self.total_ms() / steps as f64
    }

    pub fn steps_per_sec(&self, steps: usize) -> f64 {
        let total = self.total_ms();
        if steps == 0 || total <= 0.0 {
            return 0.0;
        }
        1000.0 * steps as f64 / total
    }

    pub fn force_ns_per_particle_step(&self, steps: usize, particles: usize) -> f64 {
        let denom = (steps.saturating_mul(particles)) as f64;
        if denom == 0.0 {
            return 0.0;
        }
        self.force_ms * 1_000_000.0 / denom
    }
}

#[cfg(test)]
mod tests {
    use super::RunStats;

    fn stats() -> RunStats {
        RunStats {
            build_ms: 1.0,
            force_ms: 4.0,
            integrate_ms: 3.0,
            peak_node_count: 4,
            node_capacity: 8,
            particle_count: 4,
            particle_bytes: 64,
            node_pool_bytes: 32,
            traversal_stack_bytes: 0,
            tree_build_transient_bytes: 0,
        }
    }

    #[test]
    fn node_utilization_value() {
        assert_eq!(stats().node_utilization(), 0.5);
    }

    #[test]
    fn node_utilization_zero_capacity() {
        let mut s = stats();
        s.node_capacity = 0;
        assert_eq!(s.node_utilization(), 0.0);
    }

    #[test]
    fn workspace_bytes_value() {
        let mut s = stats();
        s.particle_bytes = 16;
        s.node_pool_bytes = 32;
        s.traversal_stack_bytes = 64;
        s.tree_build_transient_bytes = 128;
        assert_eq!(s.workspace_bytes(), 240);
    }

    #[test]
    fn bytes_per_particle_value() {
        let mut s = stats();
        s.particle_bytes = 4;
        s.node_pool_bytes = 8;
        s.traversal_stack_bytes = 16;
        s.tree_build_transient_bytes = 32;
        // workspace (4 + 8 + 16 + 32) / 4 particles = 15.0
        assert_eq!(s.bytes_per_particle(), 15.0);
    }

    #[test]
    fn bytes_per_particle_zero_particles() {
        let mut s = stats();
        s.particle_count = 0;
        assert_eq!(s.bytes_per_particle(), 0.0);
    }

    #[test]
    fn avg_step_ms_value() {
        // total 8.0 / 2 steps = 4.0
        assert_eq!(stats().avg_step_ms(2), 4.0);
    }

    #[test]
    fn avg_step_ms_zero_steps() {
        assert_eq!(stats().avg_step_ms(0), 0.0);
    }

    #[test]
    fn steps_per_sec_value() {
        // 1000 * 2 / 8.0 = 250.0
        assert_eq!(stats().steps_per_sec(2), 250.0);
    }

    #[test]
    fn steps_per_sec_zero_steps() {
        assert_eq!(stats().steps_per_sec(0), 0.0);
    }

    #[test]
    fn steps_per_sec_zero_time() {
        let mut s = stats();
        s.build_ms = 0.0;
        s.force_ms = 0.0;
        s.integrate_ms = 0.0;
        assert_eq!(s.steps_per_sec(2), 0.0);
    }

    #[test]
    fn force_ns_per_particle_step_value() {
        // 4.0 ms * 1_000_000 / (2 * 4) = 500000.0
        assert_eq!(stats().force_ns_per_particle_step(2, 4), 500000.0);
    }

    #[test]
    fn force_ns_per_particle_step_zero_denom() {
        assert_eq!(stats().force_ns_per_particle_step(0, 4), 0.0);
        assert_eq!(stats().force_ns_per_particle_step(2, 0), 0.0);
    }
}
