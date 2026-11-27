#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

// TODO: Re-implement this by hand so I understand it.
// impl Solution {
//     pub fn merge_two_lists(
//         list1: Option<Box<ListNode>>,
//         list2: Option<Box<ListNode>>,
//     ) -> Option<Box<ListNode>> {
//         let mut sentinel = Box::new(ListNode::new(0));
//         let mut pointer = &mut sentinel;
//
//         let mut list1 = list1;
//         let mut list2 = list2;
//
//         while let (Some(node1), Some(node2)) = (&list1, &list2) {
//             let smaller = if node1.val <= node2.val {
//                 &mut list1
//             } else {
//                 &mut list2
//             };
//             let mut node = smaller.take().unwrap();
//             *smaller = node.next.take();
//             pointer.next = Some(node);
//             pointer = pointer.next.as_mut().unwrap();
//         }
//
//         pointer.next = list1.or(list2);
//         sentinel.next
//     }
// }
//

impl Solution {
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut sentinel = Box::new(ListNode::new(0));
        let mut pointer = &mut sentinel;

        let mut list1 = list1;
        let mut list2 = list2;

        while let (Some(node1), Some(node2)) = (&list1, &list2) {
            let smaller = if node1.val <= node2.val {
                &mut list1
            } else {
                &mut list2
            };

            let mut node = smaller.take().unwrap();
            *smaller = node.next.take();
            pointer.next = Some(node);
            pointer = pointer.next.as_mut().unwrap();
        }

        pointer.next = list1.or(list2);
        sentinel.next
    }
}
