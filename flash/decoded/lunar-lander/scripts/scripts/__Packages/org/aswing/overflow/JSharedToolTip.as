class org.aswing.overflow.JSharedToolTip extends org.aswing.JToolTip
{
   var compListener;
   var disposeToolTip;
   var isWaitThenPopupEnabled;
   var setName;
   var setTipText;
   var startWaitToPopup;
   var targetedComponent;
   static var sharedInstance;
   function JSharedToolTip()
   {
      super();
      this.setName("JSharedToolTip");
   }
   static function getSharedInstance()
   {
      if(sharedInstance == undefined)
      {
         sharedInstance = new org.aswing.overflow.JSharedToolTip();
      }
      return sharedInstance;
   }
   function registerComponent(c)
   {
      c.removeEventListener(this.compListener);
      c.addEventListener(this.compListener);
      if(this.getTargetComponent() == c)
      {
         this.setTipText(c.getToolTipText());
      }
   }
   function unregisterComponent(c)
   {
      c.removeEventListener(this.compListener);
      if(this.getTargetComponent() == c)
      {
         this.disposeToolTip();
         this.targetedComponent = null;
      }
   }
   function setTargetComponent(c)
   {
      this.registerComponent(c);
   }
   function getTargetComponent()
   {
      return this.targetedComponent;
   }
   function __compRollOver(source)
   {
      if(source.getToolTipText() != null && this.isWaitThenPopupEnabled())
      {
         this.targetedComponent = source;
         this.setTipText(this.targetedComponent.getToolTipText());
         this.startWaitToPopup();
      }
   }
   function __compRollOut(source)
   {
      if(source == this.targetedComponent && this.isWaitThenPopupEnabled())
      {
         this.disposeToolTip();
         this.targetedComponent = null;
      }
   }
}
