// ObjectBox Entity Models for Vector Search
//
// These entities use ObjectBox's native HNSW vector index for
// fast nearest-neighbor search (<10ms for 1M vectors).

import 'package:objectbox/objectbox.dart';

/// Embedding dimension for Phi-4 Mini model
/// Note: Verify this by checking the actual model output dimension
const kEmbeddingDimension = 3072;

/// A note with its vector embedding for semantic search
@Entity()
class NoteEmbedding {
  @Id()
  var id = 0;

  /// The unique identifier of the note (e.g., file path or UUID)
  @Unique()
  String noteId;

  /// The note title for display
  String title;

  /// A preview of the note content
  String? preview;

  /// The vector embedding for semantic search
  /// Using HNSW index for fast nearest-neighbor queries
  @HnswIndex(dimensions: kEmbeddingDimension)
  @Property(type: PropertyType.floatVector)
  List<double>? vector;

  /// When this embedding was last updated
  @Property(type: PropertyType.date)
  DateTime updatedAt;

  /// Optional metadata as JSON string
  String? metadata;

  NoteEmbedding({
    required this.noteId,
    required this.title,
    this.preview,
    this.vector,
    DateTime? updatedAt,
    this.metadata,
  }) : updatedAt = updatedAt ?? DateTime.now();
}
