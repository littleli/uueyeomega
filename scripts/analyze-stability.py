#!/usr/bin/env python3
"""Summarize flushed read-only CLI/native soak records without dropping failed attempts."""
import collections,json,math,sys
from pathlib import Path

def summarize(path):
    events=[json.loads(line) for line in Path(path).read_text().splitlines() if line.strip()]
    records=[]
    for event in events:
        if event.get('event')=='refresh-read':
            record=dict(event['sample']);record['unix_ms']=event['unix_ms'];records.append(record)
        elif 'cycle' in event:
            record=dict(event.get('sample',event));record['unix_ms']=event['unix_ms'];records.append(record)
    def percentile(values,p):
        values=sorted(values)
        return round(values[min(len(values)-1,math.ceil(p*len(values))-1)],3) if values else None
    attempts=[attempt for record in records for attempt in record.get('attempts',[record])]
    durations=[r['elapsed_ms'] for r in records]
    errors=collections.Counter(a.get('error') for a in attempts if not a['ok'])
    return dict(file=str(path),reads=len(records),successful=sum(r['ok'] for r in records),
        unrecovered=sum(not r['ok'] and not r.get('cancelled',False) for r in records),
        cancelled=sum(r.get('cancelled',False) for r in records),
        first_attempt_failures=sum(not r.get('attempts',[r])[0]['ok'] for r in records),
        retried_reads=sum(len(r.get('attempts',[r]))>1 for r in records),
        recovered_after_retry=sum(r['ok'] and len(r.get('attempts',[r]))>1 for r in records),
        attempt_records=len(attempts),max_attempts=max((len(r.get('attempts',[r])) for r in records),default=0),
        read_span_seconds=round((max(r['unix_ms'] for r in records)-min(r['unix_ms'] for r in records))/1000,3) if records else 0,
        latency_ms=dict(p50=percentile(durations,.5),p95=percentile(durations,.95),p99=percentile(durations,.99),maximum=max(durations,default=0)),
        reads_by_ip=dict(collections.Counter(r['ip'] for r in records)),attempt_errors=dict(errors),
        lifecycle_events=dict(collections.Counter(e.get('event') for e in events if 'event' in e)))
if __name__=='__main__':
    print(json.dumps([summarize(path) for path in sys.argv[1:]],indent=2))
