"""Cheap checks of actual native fixture scenarios against the public restore contract."""
import pathlib,sys,unittest
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parents[1]))
from test_readiness import restore_scenarios

class RestoreContract(unittest.TestCase):
    def test_direct_child_policy_for_both_platforms(self):
        for root in (pathlib.PurePosixPath('/encrypted/work'),pathlib.PureWindowsPath('R:/encrypted/work')):
            with self.subTest(root=root):
                scenarios=restore_scenarios(root)
                self.assertEqual([accepted for _,_,accepted in scenarios],[False,True])
                self.assertEqual(scenarios[0][1],scenarios[1][1])
                for workspace,destination,accepted in scenarios:
                    self.assertEqual(destination.parent==workspace,accepted)
                    self.assertIn('café',destination.name)
                    self.assertLess(len(str(destination)),260)

if __name__=='__main__':unittest.main()
