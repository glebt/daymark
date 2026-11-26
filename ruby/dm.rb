#!/usr/bin/env ruby
# frozen_string_literal: true

require "date"
require_relative "logic"

def usage_and_exit(message = nil)
  warn "Error: #{message}" if message
  warn "Usage: #{File.basename($PROGRAM_NAME)} <path/to/existing/file> <date in format: YYYY-MM-DD>"
  exit 1
end

# 1. Exactly two arguments
usage_and_exit("expected exactly 2 arguments, got #{ARGV.size}") unless ARGV.size == 2

file_name, date_str = ARGV

# 2. File exists
usage_and_exit("file not found: #{file_name}") unless File.file?(file_name)

# 3. Date is in YYYY-MM-DD format (and is a real calendar date)
unless date_str.match?(/\A\d{4}-\d{2}-\d{2}\z/)
  usage_and_exit("date must be in YYYY-MM-DD format, got: #{date_str}")
end

begin
  date = Date.strptime(date_str, "%Y-%m-%d")
rescue Date::Error
  usage_and_exit("invalid calendar date: #{date_str}")
end

find_events(file_name, date_str).each do |event|
  puts event['title']
end
