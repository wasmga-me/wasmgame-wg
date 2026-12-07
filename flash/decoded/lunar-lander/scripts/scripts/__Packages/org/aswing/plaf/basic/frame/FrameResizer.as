class org.aswing.plaf.basic.frame.FrameResizer extends org.aswing.resizer.DefaultResizer
{
   var setResizeArrowColor;
   var setResizeArrowDarkColor;
   var setResizeArrowLightColor;
   function FrameResizer()
   {
      super();
      this.setResizeArrowColor(org.aswing.UIManager.getColor("Frame.resizeArrow"));
      this.setResizeArrowLightColor(org.aswing.UIManager.getColor("Frame.resizeArrowLight"));
      this.setResizeArrowDarkColor(org.aswing.UIManager.getColor("Frame.resizeArrowDark"));
   }
}
