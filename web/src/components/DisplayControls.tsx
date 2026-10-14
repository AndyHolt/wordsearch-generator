import type { DisplayCase } from "@/wordsearch/display";
import { Field, FieldLabel } from "@/components//ui/field";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";

export interface DisplayControlsProps {
  displayCase: DisplayCase;
  setDisplayCase: (displayCase: DisplayCase) => void;
}

export function DisplayControls({ displayCase, setDisplayCase }: DisplayControlsProps) {
  function handleValueChange(newValue: string[]) {
    if (newValue.length == 0) return;

    let newCase = newValue[0];
    switch (newCase) {
      case "upper":
      case "lower":
        return setDisplayCase(newCase);
      default: {
        throw new Error(`unexpected display case: ${newCase}`);
      }
    }
  }

  return (
    <Field>
      <FieldLabel>Display Case</FieldLabel>
      <ToggleGroup
        value={[displayCase]}
        onValueChange={(value) => handleValueChange(value)}
        variant="outline"
      >
        <ToggleGroupItem value="lower" aria-label="Lowercase">
          abc
        </ToggleGroupItem>
        <ToggleGroupItem value="upper" aria-label="Uppercase">
          ABC
        </ToggleGroupItem>
      </ToggleGroup>
    </Field>
  );
}
