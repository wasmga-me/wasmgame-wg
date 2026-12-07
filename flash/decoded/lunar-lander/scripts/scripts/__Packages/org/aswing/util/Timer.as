class org.aswing.util.Timer extends org.aswing.util.AbstractImpulser implements org.aswing.util.Impulser
{
   var fireActionEvent;
   var intervalID;
   var isInitalFire;
   var repeats;
   function Timer(delay, repeats)
   {
      super(delay,repeats);
      this.intervalID = null;
   }
   function start()
   {
      this.isInitalFire = true;
      clearInterval(this.intervalID);
      this.intervalID = setInterval(this,"fireActionPerformed",this.getInitialDelay());
   }
   function isRunning()
   {
      return this.intervalID != null;
   }
   function stop()
   {
      clearInterval(this.intervalID);
      this.intervalID = null;
   }
   function restart()
   {
      stop();
      this.start();
   }
   function fireActionPerformed()
   {
      if(this.isInitalFire)
      {
         this.isInitalFire = false;
         if(this.repeats)
         {
            clearInterval(this.intervalID);
            this.intervalID = setInterval(this,"fireActionPerformed",this.getDelay());
         }
         else
         {
            stop();
         }
      }
      this.fireActionEvent();
   }
}
