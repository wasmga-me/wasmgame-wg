class edu.colorado.phet.flashcommon.UpdateInstallationDetailsDialog extends edu.colorado.phet.flashcommon.CommonDialog
{
   var common;
   var okButton;
   var tabHandler;
   var window;
   function UpdateInstallationDetailsDialog()
   {
      super("updateInstallationDetails",_level0.common.strings["get"]("NewVersionAvailable","New Version Available"));
      this.window.getContentPane().setLayout(new org.aswing.SoftBoxLayout(org.aswing.SoftBoxLayout.Y_AXIS));
      var _loc4_ = "";
      _loc4_ += this.common.strings["get"]("InstallerInfo1","Keeping your PhET Offline Website Installation up-to-date ensures that you have access to the newest PhET simulations and supplemental materials.") + "\n\n";
      _loc4_ += this.common.strings["get"]("InstallerInfo2","If you choose to get the newest version, a web browser will open to the PhET website, where you can download the PhET Offline Website Installer.");
      var _loc3_ = new org.aswing.JTextArea(_loc4_,0,0);
      _loc3_.setHtml(true);
      _loc3_.setEditable(false);
      _loc3_.setCSS(edu.colorado.phet.flashcommon.FlashCommon.LINK_STYLE_SHEET);
      _loc3_.setMultiline(true);
      _loc3_.setBackground(this.common.backgroundColor);
      _loc3_.setBorder(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(5,5,5,5)));
      _loc3_.setWidth(250);
      _loc3_.setWordWrap(true);
      this.window.getContentPane().append(_loc3_);
      this.window.getContentPane().append(new org.aswing.JSpacer(5,5));
      var _loc6_ = new org.aswing.JPanel(new org.aswing.FlowLayout());
      this.okButton = new org.aswing.JButton(this.common.strings["get"]("Close","Close"));
      this.okButton.addEventListener(org.aswing.Component.ON_RELEASE,org.aswing.util.Delegate.create(this,this.closeClicked));
      edu.colorado.phet.flashcommon.CommonButtons.padButtonAdd(this.okButton,_loc6_);
      var _loc5_ = new org.aswing.JPanel(new org.aswing.CenterLayout());
      _loc5_.append(_loc6_);
      this.window.getContentPane().append(_loc5_);
      this.displayMe();
   }
   function setupTabHandler()
   {
      this.tabHandler.addAsWingButton(this.okButton);
   }
   function closeClicked(src)
   {
      this.manualClose();
   }
}
