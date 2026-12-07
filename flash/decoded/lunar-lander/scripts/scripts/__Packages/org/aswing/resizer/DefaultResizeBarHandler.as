class org.aswing.resizer.DefaultResizeBarHandler
{
   var arrowRotation;
   var mc;
   var resizer;
   var strategy;
   function DefaultResizeBarHandler(resizer, barMC, arrowRotation, strategy)
   {
      this.resizer = resizer;
      this.mc = barMC;
      this.arrowRotation = arrowRotation;
      this.strategy = strategy;
      this.handle();
   }
   static function createHandler(resizer, barMC, arrowRotation, strategy)
   {
      return new org.aswing.resizer.DefaultResizeBarHandler(resizer,barMC,arrowRotation,strategy);
   }
   function handle()
   {
      this.mc.onRollOver = org.aswing.util.Delegate.create(this,this.__onRollOver);
      this.mc.onRollOut = org.aswing.util.Delegate.create(this,this.__onRollOut);
      this.mc.onPress = org.aswing.util.Delegate.create(this,this.__onPress);
      this.mc.onRelease = org.aswing.util.Delegate.create(this,this.__onRelease);
      this.mc.onReleaseOutside = org.aswing.util.Delegate.create(this,this.__onReleaseOutside);
   }
   function __onRollOver()
   {
      this.showArrowToMousePos();
      this.mc.onMouseMove = org.aswing.util.Delegate.create(this,this.showArrowToMousePos);
   }
   function __onRollOut()
   {
      this.mc.onMouseMove = undefined;
      this.resizer.hideArrow();
   }
   function __onPress()
   {
      this.resizer.startDragArrow();
      this.startResize();
      this.mc.onMouseMove = org.aswing.util.Delegate.create(this,this.resizing);
   }
   function __onRelease()
   {
      this.resizer.stopDragArrow();
      this.mc.onMouseMove = undefined;
      this.finishResize();
   }
   function __onReleaseOutside()
   {
      this.__onRelease();
      this.resizer.hideArrow();
   }
   function showArrowToMousePos()
   {
      this.resizer.setArrowRotation(this.arrowRotation);
      this.resizer.showArrowToMousePos(this.arrowRotation);
   }
   function startResize()
   {
      this.resizer.startResize(this.strategy);
   }
   function resizing()
   {
      this.resizer.resizing(this.strategy);
   }
   function finishResize()
   {
      this.resizer.finishResize(this.strategy);
   }
}
