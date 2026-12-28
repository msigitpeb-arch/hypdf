-- Presses the button of Hyper PDF with the given label, or else the first one containing it.
on run {wanted}
  tell application "System Events" to tell process "Hyper PDF"
    set found to {}
    set fallback to missing value
    -- Kept in a variable: a repeat over the property itself reads no elements.
    set elements to entire contents of window 1
    repeat with element in elements
      try
        if role of element is "AXButton" then
          set labels to {(name of element as text), (description of element as text)}
          set label to (item 1 of labels) & "/" & (item 2 of labels)
          set end of found to label
          if labels contains wanted then
            click element
            return "Clicked " & label
          end if
          if fallback is missing value and label contains wanted then set fallback to contents of element
        end if
      end try
    end repeat
    if fallback is not missing value then
      click fallback
      return "Clicked the first button containing " & wanted
    end if
    error "No button " & wanted & " among " & (count of elements) & " elements: " & (found as text)
  end tell
end run
