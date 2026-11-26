package main

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"time"
)

func usageAndExit(message string) {
	if message != "" {
		fmt.Fprintf(os.Stderr, "Error: %s\n", message)
	}
	fmt.Fprintf(os.Stderr, "Usage: %s <path/to/existing/file> <date in format: YYYY-MM-DD>\n",
		filepath.Base(os.Args[0]))
	os.Exit(1)
}

func main() {
	// 1. Exactly two arguments
	if len(os.Args) != 3 {
		usageAndExit(fmt.Sprintf("expected exactly 2 arguments, got %d", len(os.Args)-1))
	}

	fileName := os.Args[1]
	dateStr := os.Args[2]

	// 2. File exists
	fileInfo, err := os.Stat(fileName)
	if err != nil || fileInfo.IsDir() {
		usageAndExit(fmt.Sprintf("file not found: %s", fileName))
	}

	// 3. Date is in YYYY-MM-DD format
	matched, _ := regexp.MatchString(`^\d{4}-\d{2}-\d{2}$`, dateStr)
	if !matched {
		usageAndExit(fmt.Sprintf("date must be in YYYY-MM-DD format, got: %s", dateStr))
	}

	// 4. Date is a real calendar date
	parsedDate, err := time.Parse("2006-01-02", dateStr)
	if err != nil {
		usageAndExit(fmt.Sprintf("invalid calendar date: %s", dateStr))
	}

	// Additional validation: ensure the parsed date matches the input string
	// (catches cases like 2026-02-30 which might parse but represent an invalid date)
	if parsedDate.Format("2006-01-02") != dateStr {
		usageAndExit(fmt.Sprintf("invalid calendar date: %s", dateStr))
	}

	// Find and print events
	events, err := FindEvents(fileName, dateStr)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error reading events: %v\n", err)
		os.Exit(1)
	}

	for _, event := range events {
		fmt.Println(event.Title)
	}
}
