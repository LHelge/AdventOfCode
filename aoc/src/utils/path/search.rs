use pathfinding::prelude as pf;
use std::hash::Hash;

/// A search problem described by its successor states.
pub trait Search {
    type State: Eq + Hash + Clone;

    fn start(&self) -> Self::State;
    fn successors(&self, state: &Self::State) -> impl IntoIterator<Item = Self::State>;
    fn success(&self, state: &Self::State) -> bool;

    fn step_cost(&self, _from: &Self::State, _to: &Self::State) -> usize {
        1
    }

    fn weighted_successors(
        &self,
        state: &Self::State,
    ) -> impl IntoIterator<Item = (Self::State, usize)> {
        self.successors(state).into_iter().map(move |next| {
            let cost = self.step_cost(state, &next);
            (next, cost)
        })
    }

    fn bfs(&self) -> Option<Vec<Self::State>> {
        pf::bfs(
            &self.start(),
            |state| self.successors(state).into_iter().collect::<Vec<_>>(),
            |state| self.success(state),
        )
    }

    fn dijkstra(&self) -> Option<(Vec<Self::State>, usize)> {
        pf::dijkstra(
            &self.start(),
            |state| {
                self.weighted_successors(state)
                    .into_iter()
                    .collect::<Vec<_>>()
            },
            |state| self.success(state),
        )
    }
}

/// Adds a lower bound on the remaining cost, which enables A*.
pub trait Heuristic: Search {
    fn heuristic(&self, state: &Self::State) -> usize;

    fn astar(&self) -> Option<(Vec<Self::State>, usize)> {
        pf::astar(
            &self.start(),
            |state| {
                self.weighted_successors(state)
                    .into_iter()
                    .collect::<Vec<_>>()
            },
            |state| self.heuristic(state),
            |state| self.success(state),
        )
    }

    fn astar_bag(&self) -> Option<(Vec<Vec<Self::State>>, usize)> {
        pf::astar_bag_collect(
            &self.start(),
            |state| {
                self.weighted_successors(state)
                    .into_iter()
                    .collect::<Vec<_>>()
            },
            |state| self.heuristic(state),
            |state| self.success(state),
        )
    }
}

/// A search problem described by actions instead of successor states.
pub trait Actions {
    type State: Eq + Hash + Clone;
    type Action;

    fn start(&self) -> Self::State;
    fn actions(&self, state: &Self::State) -> impl IntoIterator<Item = Self::Action>;
    fn apply(&self, state: &Self::State, action: &Self::Action) -> Option<Self::State>;
    fn success(&self, state: &Self::State) -> bool;

    fn cost(&self, _state: &Self::State, _action: &Self::Action) -> usize {
        1
    }

    fn replay(&self, path: &[Self::State]) -> Vec<Self::Action> {
        path.windows(2)
            .filter_map(|step| {
                self.actions(&step[0])
                    .into_iter()
                    .filter(|action| self.apply(&step[0], action).as_ref() == Some(&step[1]))
                    .min_by_key(|action| self.cost(&step[0], action))
            })
            .collect()
    }
}

impl<T: Actions> Search for T {
    type State = T::State;

    fn start(&self) -> Self::State {
        Actions::start(self)
    }

    fn successors(&self, state: &Self::State) -> impl IntoIterator<Item = Self::State> {
        self.actions(state)
            .into_iter()
            .filter_map(move |action| self.apply(state, &action))
    }

    fn success(&self, state: &Self::State) -> bool {
        Actions::success(self, state)
    }

    fn weighted_successors(
        &self,
        state: &Self::State,
    ) -> impl IntoIterator<Item = (Self::State, usize)> {
        self.actions(state).into_iter().filter_map(move |action| {
            let next = self.apply(state, &action)?;
            Some((next, self.cost(state, &action)))
        })
    }
}

// TODO: Add some tests and examples
