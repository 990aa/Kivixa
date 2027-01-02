import 'dart:io';

import 'package:code_text_field/code_text_field.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:kivixa/data/file_manager/file_manager.dart';
import 'package:kivixa/data/flavor_config.dart';
import 'package:kivixa/pages/markdown/advanced_markdown_editor.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  late Directory tempDir;
  late String testFilePath;

  setUpAll(() async {
    FlavorConfig.setup();
    SharedPreferences.setMockInitialValues({});

    // Create temp dir
    tempDir = await Directory.systemTemp.createTemp('kivixa_markdown_test_');

    // Use RAW PATHS to bypass internal FileManager concatenation logic
    FileManager.shouldUseRawFilePath = true;

    // Create dummy file
    final fullPath = '${tempDir.path}/test.md'.replaceAll('\\', '/');
    final file = File(fullPath);
    if (!file.parent.existsSync()) {
      await file.parent.create(recursive: true);
    }
    await file.writeAsString('# Hello World');

    testFilePath = fullPath.substring(0, fullPath.length - 3);
  });

  tearDownAll(() async {
    try {
      if (tempDir.existsSync()) {
        await tempDir.delete(recursive: true);
      }
    } catch (e) {
      debugPrint('Warning: Failed to cleanup temp dir: $e');
    }
  });

  group('AdvancedMarkdownEditor Widget Tests', () {
    testWidgets('should render with three tabs (Edit, Preview, Split)', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(home: AdvancedMarkdownEditor(filePath: testFilePath)),
      );

      await tester.pump(const Duration(seconds: 1));

      expect(find.byType(TabBar), findsOneWidget);
      expect(find.byType(Tab), findsNWidgets(3));
      expect(find.text('Edit'), findsOneWidget);
    });

    testWidgets('should display code editor in edit tab', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(home: AdvancedMarkdownEditor(filePath: testFilePath)),
      );

      await tester.pump(const Duration(seconds: 1));

      expect(find.byType(CodeField), findsOneWidget);
      final codeField = tester.widget<CodeField>(find.byType(CodeField));
      const markdownContent =
          'hello how are you\n\n```python\nprint("hi")\n```\n\n---\n\n'
          '- **good to see you**\n\n> what are you doing\n\n- [x] okay\n\n---\n\nji';
      expect(codeField.enabled, isTrue);
      expect(codeField.textStyle?.color?.computeLuminance(), lessThan(0.5));
      final codeController = codeField.controller;
      codeController.text = markdownContent;
      await tester.pump();

      final editor = find
          .descendant(
            of: find.byType(CodeField),
            matching: find.byType(EditableText),
          )
          .last;
      final editableText = tester.widget<EditableText>(editor);
      final renderEditable = tester
          .state<EditableTextState>(editor)
          .renderEditable;

      expect(editableText.controller.text, markdownContent);
      expect(editableText.readOnly, isFalse);
      expect(renderEditable.text?.toPlainText(), markdownContent);
      expect(editableText.style.color, isNotNull);
      expect(editableText.style.color!.computeLuminance(), lessThan(0.5));

      await tester.tap(editor);
      await tester.pump();
      expect(editableText.focusNode.hasFocus, isTrue);

      await tester.enterText(editor, 'Updated markdown');
      await tester.pump();
      expect(
        tester.widget<CodeField>(find.byType(CodeField)).controller.text,
        'Updated markdown',
      );
    });

    testWidgets('shows export action and markdown export option', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(home: AdvancedMarkdownEditor(filePath: testFilePath)),
      );

      await tester.pump(const Duration(seconds: 1));

      expect(find.byIcon(Icons.file_download), findsOneWidget);

      await tester.tap(find.byIcon(Icons.file_download));
      await tester.pumpAndSettle();

      expect(find.text('Export as .md'), findsOneWidget);
      expect(find.text('Export as .txt'), findsOneWidget);
    });

    testWidgets('should render preview without throwing', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(home: AdvancedMarkdownEditor(filePath: testFilePath)),
      );

      await tester.pump(const Duration(seconds: 1));

      await tester.tap(find.text('Preview'));
      await tester.pumpAndSettle();

      expect(tester.takeException(), isNull);
      expect(find.byType(CodeField), findsNothing);
    });

    testWidgets('should render split mode with editor and preview', (
      WidgetTester tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(home: AdvancedMarkdownEditor(filePath: testFilePath)),
      );

      await tester.pump(const Duration(seconds: 1));

      final controllerBeforeThemeChange = tester
          .widget<CodeField>(find.byType(CodeField))
          .controller;
      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData(brightness: Brightness.dark),
          home: AdvancedMarkdownEditor(filePath: testFilePath),
        ),
      );
      await tester.pumpAndSettle();

      expect(
        tester.widget<CodeField>(find.byType(CodeField)).controller,
        same(controllerBeforeThemeChange),
      );

      await tester.tap(find.text('Split'));
      await tester.pumpAndSettle();

      expect(tester.takeException(), isNull);
      expect(find.byType(CodeField), findsOneWidget);

      final editor = find
          .descendant(
            of: find.byType(CodeField),
            matching: find.byType(EditableText),
          )
          .last;
      await tester.tap(editor);
      await tester.enterText(editor, 'Updated markdown');
      await tester.pump();

      expect(
        tester.widget<CodeField>(find.byType(CodeField)).controller.text,
        'Updated markdown',
      );
    });

    // NOTE: Other tests (Preview, Split Mode, Title, Toolbar, etc.) were removed
    // due to difficulties in mocking the complex FileManager and native dependencies
    // (Rust/SmoothMarkdown) in the unit test environment.
    // To properly test these features, integration tests with full environment setup are recommended.
  });
}
