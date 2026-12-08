class Controller
{
   var controlled;
   var enabled;
   var i;
   var ids;
   var thisGame;
   function Controller(obj, g)
   {
      this.thisGame = g;
      if(obj != null)
      {
         this.setControlled(obj);
         this.controlled.controller = this;
         Key.addListener(this);
      }
      else
      {
         trace("invalid object passed to SwimController constructor");
      }
   }
   function update()
   {
      this.onKeyDown();
      this.onKeyUp();
   }
   function onKeyDown()
   {
      var _loc2_ = this.controlled.get_clip();
      if(this.controlled != null)
      {
         if(Key.isDown(27))
         {
            this.thisGame.ui.togglePause();
         }
      }
   }
   function onKeyUp()
   {
   }
   function enable(obj)
   {
      this.enabled = true;
      this.stopAll();
      Key.addListener(this);
      this.setControlled(obj);
      this.update();
   }
   function disable()
   {
      this.enabled = false;
      this.stopAll();
      Key.removeListener(this);
      this.setControlled(null);
   }
   function getControlled()
   {
      return this.controlled;
   }
   function setControlled(obj)
   {
      this.controlled = obj;
   }
   function stopAll()
   {
      this.i = 0;
      while(this.i < this.ids.length)
      {
         trace(this.ids[this.i]);
         clearInterval(this.ids[this.i]);
         this.i++;
      }
   }
}
