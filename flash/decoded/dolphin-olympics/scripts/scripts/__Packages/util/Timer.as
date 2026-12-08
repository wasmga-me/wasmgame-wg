class util.Timer extends observer.Observable
{
   var running;
   var runningTime;
   var timePassed;
   var timerID;
   var timerName;
   function Timer(t, tName, start)
   {
      super();
      this.runningTime = t;
      this.timerName = tName;
      this.resetTimer();
      this.running = false;
      if(start)
      {
         this.startTimer();
      }
   }
   function resetTimer()
   {
      clearInterval(this.timerID);
      this.timePassed = 0;
      this.changed = true;
      this.notifyObservers("timer reset");
   }
   function startTimer()
   {
      if(!this.running)
      {
         this.running = true;
         this.timerID = setInterval(this,"tickTimer",100);
         this.changed = true;
         this.notifyObservers("timer started");
      }
      else
      {
         trace(this.timerName + " already running...");
      }
   }
   function stopTimer()
   {
      clearInterval(this.timerID);
      this.changed = true;
      this.notifyObservers("timer stopped");
      trace("timer stopped");
   }
   function getTimeLeft()
   {
      return this.runningTime - this.timePassed;
   }
   function tickTimer()
   {
      this.timePassed += 0.1;
      if(this.timePassed >= this.runningTime)
      {
         this.changed = true;
         this.notifyObservers(this.timerName + " done");
         this.stopTimer();
      }
   }
}
