import { useState } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Field, FieldError, FieldLegend, FieldSet } from "@/components/ui/field";
import { Sortable, SortableContent, SortableItem } from "@/components/ui/sortable";
import { GripVertical, Trash } from "lucide-react";

export interface WordListProps {
  words: string[];
  setWords: (newWords: string[]) => void;
}

export function WordList({ words, setWords }: WordListProps) {
  const [newWord, setNewWord] = useState("");

  const isEmpty = newWord.trim().length == 0;
  const isDuplicate = words
    .map((w) => w.trim().toLocaleLowerCase())
    .includes(newWord.trim().toLocaleLowerCase());

  function submitWord() {
    if (isEmpty || isDuplicate) return;

    setWords([...words, newWord.trim()]);
    setNewWord("");
  }

  function deleteWord(word: string) {
    console.log("In deleteWord handler");
    if (!words.includes(word)) return;
    setWords(words.filter((w) => w != word));
  }

  return (
    <form action={submitWord}>
      <FieldSet className="gap-y-2">
        <FieldLegend>Words</FieldLegend>
        <div>
          <Sortable value={words} onValueChange={setWords}>
            <SortableContent className="flex flex-col gap-y-2">
              {words.map((word) => (
                <SortableItem
                  key={word}
                  value={word}
                  asHandle
                  render={
                    <div className="flex gap-2 items-center rounded-md border border-lemon-800 shadow-sm p-2 bg-background" />
                  }
                >
                  <GripVertical className="size-4" />
                  <span className="flex-1 wrap-anywhere">{word}</span>
                  <Button
                    variant="ghost"
                    size="icon"
                    className="hover:text-destructive hover:bg-destructive/20 focus-visible:border-destructive/40 focus-visible:ring-destructive/20 dark:hover:bg-destructive/30 dark:focus-visible:ring-destructive/40"

                    onPointerDown={(e) => e.stopPropagation()}
                    onKeyDown={(e) => e.stopPropagation()}
                    onMouseDown={(e) => e.stopPropagation()}
                    onTouchStart={(e) => e.stopPropagation()}
                    onClick={() => deleteWord(word)}
                  >
                    <Trash />
                  </Button>
                </SortableItem>
              ))}
            </SortableContent>
          </Sortable>
          {words.length == 0 && <div className="italic text-gray-500 mb-2">No words yet</div>}
        </div>
        <Field data-invalid={isDuplicate} className="gap-y-1">
          <div className="flex gap-x-2">
            <Input
              value={newWord}
              onChange={(event) => setNewWord(event.target.value)}
              placeholder="Add word..."
              aria-invalid={isDuplicate}
              className="bg-background"
            />
            <Button type="submit" disabled={isEmpty || isDuplicate}>
              Add word
            </Button>
          </div>
          {isDuplicate && <FieldError>Duplicate words are not allowed</FieldError>}
        </Field>
      </FieldSet>
    </form>
  );
}
