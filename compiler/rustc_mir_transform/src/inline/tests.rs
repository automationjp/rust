use super::{BasicBlock, DenseBitSet, VisitedBlocks};

#[test]
fn visited_blocks_match_dense_set_across_word_boundary() {
    for count in [1, 2, 31, 32, 33, 63, 64, 65, 127, 128, 129, 1024] {
        let mut actual = VisitedBlocks::new(count);
        let mut expected = DenseBitSet::new_empty(count);
        assert_eq!(matches!(actual, VisitedBlocks::Small(_)), count <= 64);
        // Revisit blocks before and after visiting every successor.
        for index in (0..count).rev().step_by(2).chain(0..count).chain((0..count).rev()) {
            let bb = BasicBlock::from_usize(index);
            assert_eq!(actual.insert(bb), expected.insert(bb), "{count} {index}");
        }
    }
}
