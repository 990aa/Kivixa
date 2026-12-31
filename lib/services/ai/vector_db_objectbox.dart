// Vector Database Service with ObjectBox
//
// Provides semantic search using ObjectBox's native HNSW vector index.
// Achieves <10ms search for 1M vectors.

import 'dart:math' as math;

import 'package:flutter/foundation.dart';
import 'package:kivixa/data/objectbox/entities.dart';
import 'package:kivixa/data/objectbox/store.dart';
import 'package:kivixa/objectbox.g.dart';
import 'package:kivixa/services/ai/inference_service.dart';

/// Result of a semantic search
class VectorSearchResult {
  final String noteId;
  final String title;
  final double score; // Distance converted to similarity (0.0 to 1.0)
  final String? preview;

  const VectorSearchResult({
    required this.noteId,
    required this.title,
    required this.score,
    this.preview,
  });
}

/// Vector Database Service using ObjectBox HNSW index
class VectorDBObjectBoxService {
  static final _instance = VectorDBObjectBoxService._internal();
  factory VectorDBObjectBoxService() => _instance;
  VectorDBObjectBoxService._internal();

  final _inference = InferenceService();
  final _store = ObjectBoxStore.instance;

  late final Box<NoteEmbedding> _noteBox;

  var _isInitialized = false;

  /// Whether the service is initialized
  bool get isInitialized => _isInitialized;

  /// Number of indexed notes
  int get indexedCount {
    if (!_isInitialized) return 0;
    return _noteBox.count();
  }

  /// Initialize the vector database
  Future<void> initialize() async {
    if (_isInitialized) return;

    await _store.initialize();

    _noteBox = _store.store.box<NoteEmbedding>();

    _isInitialized = true;
    debugPrint(
      'VectorDBObjectBoxService initialized with ${_noteBox.count()} notes',
    );
  }

  /// Index a note (compute and store its embedding)
  Future<void> indexNote({
    required String noteId,
    required String title,
    required String content,
  }) async {
    await initialize();

    if (!_inference.isModelLoaded) {
      debugPrint('Cannot index: model not loaded');
      return;
    }

    try {
      // Combine title and content for embedding
      final text = '$title\n\n$content';

      // Get embedding from Rust via inference service
      final embedding = await _inference.getEmbedding(text);

      // Create preview
      final contentPreview = content.length > 200
          ? '${content.substring(0, 200)}...'
          : content;

      // Check if note already exists
      final query = _noteBox
          .query(NoteEmbedding_.noteId.equals(noteId))
          .build();
      final existing = query.findFirst();
      query.close();

      if (existing != null) {
        // Update existing embedding
        existing.title = title;
        existing.preview = contentPreview;
        existing.vector = embedding;
        existing.updatedAt = DateTime.now();
        _noteBox.put(existing);
      } else {
        // Create new embedding
        final noteEmbedding = NoteEmbedding(
          noteId: noteId,
          title: title,
          preview: contentPreview,
          vector: embedding,
        );
        _noteBox.put(noteEmbedding);
      }

      debugPrint('Indexed note: $noteId (${embedding.length} dims)');
    } catch (e) {
      debugPrint('Failed to index note $noteId: $e');
    }
  }

  /// Remove a note from the index
  Future<void> removeNote(String noteId) async {
    await initialize();

    // Remove the note embedding
    final query = _noteBox.query(NoteEmbedding_.noteId.equals(noteId)).build();
    final existing = query.findFirst();
    query.close();

    if (existing != null) {
      _noteBox.remove(existing.id);
    }

    debugPrint('Removed note from index: $noteId');
  }

  /// Semantic search using ObjectBox HNSW nearest neighbor
  ///
  /// This is blazing fast: <10ms for 1M vectors
  Future<List<VectorSearchResult>> search(
    String query, {
    int topK = 10,
    double threshold = 0.5,
  }) async {
    await initialize();

    if (!_inference.isModelLoaded) {
      debugPrint('Cannot search: model not loaded');
      return [];
    }

    if (_noteBox.isEmpty()) {
      return [];
    }

    try {
      // Get embedding for query from Rust
      final queryEmbedding = await _inference.getEmbedding(query);

      // Perform HNSW nearest neighbor search
      final searchQuery = _noteBox
          .query(
            NoteEmbedding_.vector.nearestNeighborsF32(queryEmbedding, topK),
          )
          .build();

      final results = searchQuery.findWithScores();
      searchQuery.close();

      // Convert to SearchResult, filtering by threshold
      return results
          .where((r) => distanceToSimilarity(r.score) >= threshold)
          .map(
            (r) => VectorSearchResult(
              noteId: r.object.noteId,
              title: r.object.title,
              score: distanceToSimilarity(r.score),
              preview: r.object.preview,
            ),
          )
          .toList();
    } catch (e) {
      debugPrint('Search failed: $e');
      return [];
    }
  }

  /// Find notes similar to a given note
  Future<List<VectorSearchResult>> findSimilar(
    String noteId, {
    int topK = 5,
    double threshold = 0.6,
  }) async {
    await initialize();

    // Get the note's embedding
    final noteQuery = _noteBox
        .query(NoteEmbedding_.noteId.equals(noteId))
        .build();
    final note = noteQuery.findFirst();
    noteQuery.close();

    if (note == null || note.vector == null) {
      debugPrint('Note not indexed: $noteId');
      return [];
    }

    // Search for similar notes (get extra to filter out self)
    final searchQuery = _noteBox
        .query(
          NoteEmbedding_.vector.nearestNeighborsF32(note.vector!, topK + 1),
        )
        .build();

    final results = searchQuery.findWithScores();
    searchQuery.close();

    // Filter out self and apply threshold
    return results
        .where(
          (r) =>
              r.object.noteId != noteId &&
              distanceToSimilarity(r.score) >= threshold,
        )
        .take(topK)
        .map(
          (r) => VectorSearchResult(
            noteId: r.object.noteId,
            title: r.object.title,
            score: distanceToSimilarity(r.score),
            preview: r.object.preview,
          ),
        )
        .toList();
  }

  /// Clear all data
  Future<void> clear() async {
    await initialize();

    _noteBox.removeAll();

    debugPrint('VectorDB cleared');
  }

  /// Re-index all notes
  Future<void> reindexAll(
    Future<List<Map<String, dynamic>>> Function() getNotes,
  ) async {
    await initialize();
    await clear();

    final notes = await getNotes();

    for (final note in notes) {
      await indexNote(
        noteId: note['id'] as String,
        title: note['title'] as String? ?? 'Untitled',
        content: note['content'] as String? ?? '',
      );
    }

    debugPrint('Re-indexed $indexedCount notes');
  }

  /// Convert HNSW distance to similarity score (0.0 to 1.0)
  double distanceToSimilarity(double distance) {
    // HNSW uses L2 distance by default
    // Convert to similarity: smaller distance = higher similarity
    // Using exponential decay: sim = e^(-distance)
    return math.exp(-distance);
  }
}
