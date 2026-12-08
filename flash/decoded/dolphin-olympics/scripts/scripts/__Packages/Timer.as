class Timer extends Observable
{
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
      this.timerID = setInterval(this,"tickTimer",1000);
      this.changed = true;
      this.notifyObservers("timer started");
   }
   function stopTimer()
   {
      clearInterval(this.timerID);
      this.changed = true;
      this.notifyObservers("timer stopped");
   }
   function getTimeLeft()
   {
      return this.runningTime - this.timePassed;
   }
   function tickTimer()
   {
      this.timePassed++;
      if(this.timePassed >= this.runningTime)
      {
         this.changed = true;
         this.notifyObservers(this.timerName + " done");
         this.stopTimer();
      }
   }
}
