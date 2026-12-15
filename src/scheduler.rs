//! Deterministic host-side scheduler primitive, not yet exposed to JavaScript.
//! Virtual ticks, no wall clock, I/O, threads, promises or Node event-loop claims.
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, PartialEq, Eq)]
pub enum ScheduleError { Full, TickOverflow, SequenceOverflow }

pub struct Scheduler<T> {
    now: u64,
    seq: u64,
    capacity: usize,
    microtasks: VecDeque<T>,
    timers: BTreeMap<(u64,u64), T>,
}
impl<T> Scheduler<T> {
    pub fn new(capacity: usize) -> Self {
        Self { now: 0, seq: 0, capacity, microtasks: VecDeque::new(), timers: BTreeMap::new() }
    }
    pub fn now(&self) -> u64 { self.now }
    pub fn pending(&self) -> usize { self.microtasks.len() + self.timers.len() }
    fn check(&self) -> Result<(), ScheduleError> {
        if self.pending() >= self.capacity { Err(ScheduleError::Full) } else { Ok(()) }
    }
    pub fn microtask(&mut self, task: T) -> Result<(), ScheduleError> {
        self.check()?;
        self.microtasks.push_back(task);
        Ok(())
    }
    pub fn timer(&mut self, delay: u64, task: T) -> Result<(), ScheduleError> {
        self.check()?;
        let due = self.now.checked_add(delay).ok_or(ScheduleError::TickOverflow)?;
        let next = self.seq.checked_add(1).ok_or(ScheduleError::SequenceOverflow)?;
        self.timers.insert((due,self.seq),task);
        self.seq = next;
        Ok(())
    }
    /// Pop one task only. The caller must enforce a total execution budget.
    pub fn next_task(&mut self) -> Option<T> {
        if let Some(t) = self.microtasks.pop_front() { return Some(t); }
        let ((due,_),task) = self.timers.pop_first()?;
        self.now = due;
        Some(task)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn microtask_priority_and_fifo() {
        let mut s = Scheduler::new(4);
        s.timer(0, "timer").unwrap();
        s.microtask("a").unwrap();
        s.microtask("b").unwrap();
        assert_eq!(s.next_task(),Some("a"));
        assert_eq!(s.next_task(),Some("b"));
        assert_eq!(s.next_task(),Some("timer"));
        assert_eq!(s.next_task(),None);
    }
    #[test] fn timers_stable() {
        let mut s = Scheduler::new(3);
        s.timer(5,1).unwrap(); s.timer(2,2).unwrap(); s.timer(5,3).unwrap();
        assert_eq!(s.next_task(),Some(2)); assert_eq!(s.now(),2);
        assert_eq!(s.next_task(),Some(1)); assert_eq!(s.now(),5);
        assert_eq!(s.next_task(),Some(3));
    }
    #[test] fn capacity_released() {
        let mut s = Scheduler::new(1);
        s.microtask(1).unwrap();
        assert_eq!(s.timer(0,2),Err(ScheduleError::Full));
        assert_eq!(s.next_task(),Some(1));
        s.timer(1,3).unwrap();
        assert_eq!(s.pending(),1);
    }
    #[test] fn overflow_rejected() {
        let mut s = Scheduler::new(2);
        s.timer(u64::MAX,1).unwrap(); assert_eq!(s.next_task(),Some(1));
        assert_eq!(s.timer(1,2),Err(ScheduleError::TickOverflow));
        assert_eq!(s.pending(),0);
    }
    #[test] fn zero_capacity() {
        let mut s = Scheduler::new(0);
        assert_eq!(s.microtask(1),Err(ScheduleError::Full));
    }
    #[test] fn microtask_after_timer() {
        let mut s = Scheduler::new(2);
        s.timer(1,1).unwrap(); s.timer(2,2).unwrap();
        assert_eq!(s.next_task(),Some(1));
        s.microtask(3).unwrap();
        assert_eq!(s.next_task(),Some(3)); assert_eq!(s.now(),1);
        assert_eq!(s.next_task(),Some(2));
    }
}
