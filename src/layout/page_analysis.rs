
const PAGE_SIZE: usize = 4096;
struct PageHeader {
    free_start: usize,
}

struct Page {
    page_header: PageHeader,
    slot_array: Vec<Slot>,
    data_area: Vec<u8>,
}

struct Slot {
    offset: usize,
    length: usize
}

impl Page {
    fn new() -> Page {
        Page {
            page_header: PageHeader {
                free_start: PAGE_SIZE,
            },
            slot_array: vec![],
            data_area: vec![0; PAGE_SIZE],
        }
    }

    fn insert(&mut self, data: &[u8]) -> Option<usize> {
        let slot_bytes = self.slot_array.len() * size_of::<Slot>();
        let free_space = self.page_header.free_start - slot_bytes;
        let needed = data.len() + size_of::<Slot>();

        if free_space < needed {
            return None;
        }

        let start = self.page_header.free_start - data.len();
        self.data_area[start..self.page_header.free_start]
            .copy_from_slice(data);
        let slot = Slot {
            offset: start,
            length: data.len(),
        };
        self.slot_array.push(slot);
        self.page_header.free_start = start;

        Some(self.slot_array.len() - 1)
    }
}