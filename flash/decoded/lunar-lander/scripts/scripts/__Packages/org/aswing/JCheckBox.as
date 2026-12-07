class org.aswing.JCheckBox extends org.aswing.overflow.JToggleButton
{
   var setName;
   function JCheckBox(text, icon)
   {
      super(text,icon);
      this.setName("JCheckBox");
   }
   function getUIClassID()
   {
      return "CheckBoxUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.asw.ASWingCheckBoxUI;
   }
}
