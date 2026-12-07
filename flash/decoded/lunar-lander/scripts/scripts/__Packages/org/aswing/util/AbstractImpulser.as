class org.aswing.util.AbstractImpulser extends org.aswing.EventDispatcher
{
   var addEventListener;
   var delay;
   var initialDelay;
   var isInitalFire;
   var repeats;
   function AbstractImpulser(delay, repeats)
   {
      super();
      if(delay == undefined || delay <= 0)
      {
         trace("Delay must > 0! when create a Impulser");
         throw new Error("Delay must > 0! when create a Impulser");
      }
      this.delay = delay;
      this.initialDelay = undefined;
      this.repeats = repeats != false;
      this.isInitalFire = true;
   }
   function addActionListener(func, obj)
   {
      return this.addEventListener(org.aswing.EventDispatcher.ON_ACT,func,obj);
   }
   function setDelay(delay)
   {
      if(delay == undefined || delay <= 0)
      {
         trace("Impulser should be specified delay>0! Error delay = " + delay);
         throw new Error("Impulser should be specified delay>0! Error delay = " + delay);
      }
      this.delay = delay;
   }
   function getDelay()
   {
      return this.delay;
   }
   function setInitialDelay(initialDelay)
   {
      if(initialDelay == undefined || initialDelay <= 0)
      {
         trace("Impulser should be specified initialDelay>0! Error initialDelay = " + initialDelay);
         throw new Error("Impulser should be specified initialDelay>0! Error initialDelay = " + initialDelay);
      }
      this.initialDelay = initialDelay;
   }
   function getInitialDelay()
   {
      if(this.initialDelay == undefined)
      {
         return this.delay;
      }
      return this.initialDelay;
   }
   function setRepeats(flag)
   {
      this.repeats = flag;
   }
   function isRepeats()
   {
      return this.repeats;
   }
}
