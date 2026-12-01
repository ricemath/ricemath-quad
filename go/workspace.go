package quad

// DefaultCapacity is the Rust workspace and scipy quad default interval limit.
const DefaultCapacity = 50

// Segment is one interval in the adaptive partition.
type Segment[T Float] struct {
	A, B, Result, Abserr T
	Level                uint32
}

// Workspace retains a partition with fixed capacity; routines clear it on entry.
type Workspace[T Float] struct{ segments []Segment[T] }

// NewWorkspace allocates storage for capacity intervals; nonpositive means empty.
func NewWorkspace[T Float](capacity int) *Workspace[T] {
	return &Workspace[T]{make([]Segment[T], 0, max(0, capacity))}
}

// Capacity returns the maximum number of intervals.
func (w *Workspace[T]) Capacity() int { return cap(w.segments) }

// Len returns the number of intervals.
func (w *Workspace[T]) Len() int { return len(w.segments) }

// IsEmpty reports whether the partition is empty.
func (w *Workspace[T]) IsEmpty() bool { return w.Len() == 0 }

// Clear empties the partition while retaining its capacity.
func (w *Workspace[T]) Clear() { w.segments = w.segments[:0] }

// Segments returns the current partition in routine order.
func (w *Workspace[T]) Segments() []Segment[T] { return w.segments[:len(w.segments):len(w.segments)] }

// LargestError returns the first maximum error's index, or false when empty.
func (w *Workspace[T]) LargestError() (int, bool) {
	best := 0
	for i, s := range w.segments {
		if s.Abserr > w.segments[best].Abserr {
			best = i
		}
	}
	return best, !w.IsEmpty()
}

// Sums adds results and errors in index order.
func (w *Workspace[T]) Sums() (r, e T) {
	for _, s := range w.segments {
		r, e = r+s.Result, e+s.Abserr
	}
	return r, e
}
