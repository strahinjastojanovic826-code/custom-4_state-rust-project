#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quat {
    Q0 = 0,
    Q1 = 1,
    Q2 = 2,
    Q3 = 3,
}

impl Quat {
    pub fn from_u8(val: u8) -> Self {
        match val % 4 {
            0 => Quat::Q0,
            1 => Quat::Q1,
            2 => Quat::Q2,
            _ => Quat::Q3,
        }
    }

    pub fn to_u8(self) -> u8 {
        self as u8
    }

    //Da mi je neko rekao da cu mrzeti binarni sistem
    // Niikad mu ne bi verovao

    pub fn next(self) -> Self {
        match self {
            Quat::Q0 => Quat::Q1,
            Quat::Q1 => Quat::Q2,
            Quat::Q2 => Quat::Q3,
            Quat::Q3 => Quat::Q0,
        }
    }

    pub fn as_bits(self) -> String {
        match self {
            Quat::Q0 => "00₂ (0₄)".to_string(),
            Quat::Q1 => "01₂ (1₄)".to_string(),
            Quat::Q2 => "10₂ (2₄)".to_string(),
            Quat::Q3 => "11₂ (3₄)".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct QuatWord {
    pub quats: [Quat; 2],
}

impl QuatWord {
    pub fn new(val: u32) -> Self {
        let mut quats = [Quat::Q0; 2];
        let mut temp = val;
        for i in 0..2 {
            quats[1 - i] = Quat::from_u8((temp % 4) as u8);
            temp /= 4;
        }
        Self { quats }
    }

    pub fn to_decimal(&self) -> u32 {
        let mut res = 0;
        for &q in &self.quats {
            res = res * 4 + (q.to_u8() as u32);
        }
        res
    }
}

// --- KVARTARNI KERNEL I UPRAVLJANJE PROCESIMA ---

#[derive(Clone, Debug, PartialEq)]
pub enum ProcessState {
    Ready,
    Running,
    Blocked,
}

#[derive(Clone, Debug)]
pub struct QuatPCB {
    pub pid: u8,
    pub state: ProcessState,
    pub priority: Quat,
    pub program_counter: usize,
}

pub struct QuatKernel {
    pub processes: Vec<QuatPCB>,
    pub active_pid: usize,
    pub system_uptime: u64,
}

impl Default for QuatKernel {
    fn default() -> Self {
        Self {
            processes: vec![
                QuatPCB { pid: 0, state: ProcessState::Running, priority: Quat::Q3, program_counter: 0 },
                QuatPCB { pid: 1, state: ProcessState::Ready, priority: Quat::Q2, program_counter: 4 },
                QuatPCB { pid: 2, state: ProcessState::Ready, priority: Quat::Q1, program_counter : 8 },
            ],
            active_pid: 0,
            system_uptime: 0,
        }
    }
}

//jebote zivot kad pravim na slepo

impl QuatKernel {
    // Kvartarni preemptivni scheduler u bazi 4
    pub fn schedule(&mut self) {
        if self.processes.is_empty() { return; }
        self.processes[self.active_pid].state = ProcessState::Ready;
        self.active_pid = (self.active_pid + 1) % self.processes.len();
        self.processes[self.active_pid].state = ProcessState::Running;
        self.system_uptime += 1;
    }
}

// --- HARDVERSKI I/O DRAJVERI U BAZI 4 ---

pub struct QuatDrivers {
    pub display_dirty: bool,
    pub mouse_coords: (f32, f32),
    pub audio_driver_state: Quat,
}

impl Default for QuatDrivers {
    fn default() -> Self {
        Self {
            display_dirty: true,
            mouse_coords: (0.0, 0.0),
            audio_driver_state: Quat::Q0,
        }
    }
}

impl QuatDrivers {
    pub fn update_mouse(&mut self, x: f32, y: f32) {
        self.mouse_coords = (x, y);
        self.display_dirty = true;
    }
}

// --- GLAVNI POGON KOJI SADRŽI CPU, KERNEL I DRAJVERE ---

pub struct QuatEngine {
    pub cycle_count: u64,
    pub registers: [Quat; 4],
    pub accumulator: QuatWord,
    pub ram: Vec<QuatWord>,
    pub pc: usize,
    pub carry_flag: Quat,
    pub kernel: QuatKernel,       // Naš novi Kernel
    pub drivers: QuatDrivers,     // Naši novi Drajveri
}

impl Default for QuatEngine {
    fn default() -> Self {
        Self {
            cycle_count: 0,
            registers: [Quat::Q0, Quat::Q1, Quat::Q2, Quat::Q3],
            accumulator: QuatWord::new(0),
            ram: vec![QuatWord::new(0); 16],
            pc: 0,
            carry_flag: Quat::Q0,
            kernel: QuatKernel::default(),
            drivers: QuatDrivers::default(),
        }
    }
}

impl QuatEngine {
    pub fn tick(&mut self) {
        self.cycle_count += 1;

        // Baza-4 aritmetika s prijenosom
        let val0 = self.registers[0].to_u8();
        let val1 = self.registers[1].to_u8();
        let sum_val = val0 + val1 + self.carry_flag.to_u8();
        let result_quat = Quat::from_u8(sum_val % 4);
        let carry_out = sum_val / 4;
        self.carry_flag = Quat::from_u8(carry_out);

        let combined_val = (self.registers[2].to_u8() as u32) * 4 + (result_quat.to_u8() as u32);
        self.accumulator = QuatWord::new(combined_val);

        // Rotacija registara
        let temp = self.registers[0];
        self.registers[0] = self.registers[1];
        self.registers[1] = self.registers[2];
        self.registers[2] = self.registers[3];
        self.registers[3] = temp;

        // Kernel preuzima kontrolu i vrti scheduler
        self.kernel.schedule();
    }

    pub fn quat_and(a: Quat, b: Quat) -> Quat {
        if a.to_u8() < b.to_u8() { a } else { b }
    }

    pub fn quat_or(a: Quat, b: Quat) -> Quat {
        if a.to_u8() > b.to_u8() { a } else { b }
    }

    pub fn quat_not(a: Quat) -> Quat {
        Quat::from_u8(3 - a.to_u8())
    }
}