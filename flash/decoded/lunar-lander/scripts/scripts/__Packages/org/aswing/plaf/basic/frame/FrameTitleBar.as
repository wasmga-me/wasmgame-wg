class org.aswing.plaf.basic.frame.FrameTitleBar extends org.aswing.Container
{
   var frame;
   var setName;
   function FrameTitleBar(frame)
   {
      super();
      this.setName("FrameTitleBar");
      this.frame = frame;
   }
   function setLayout(l)
   {
      if(!(l instanceof org.aswing.plaf.basic.frame.TitleBarLayout))
      {
         trace("FrameTitleBar just can accept FrameTitleBar!");
         throw new Error("FrameTitleBar just can accept FrameTitleBar!");
      }
      super.setLayout(l);
   }
   function getFrame()
   {
      return this.frame;
   }
   function updateUI()
   {
      this.setUI(org.aswing.UIManager.getUI(this));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "Frame.titleBarUI";
   }
}
