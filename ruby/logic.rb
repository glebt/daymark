require 'json'
require 'date'

def find_events(file_name, query_date)
  target = Date.iso8601(query_date)
  events = JSON.parse(File.read(file_name))

  events.select do |event|
    start_date = Date.iso8601(event['start'])
    end_date = Date.iso8601(event['end'])

    (start_date..end_date).cover?(target)
  end
end
